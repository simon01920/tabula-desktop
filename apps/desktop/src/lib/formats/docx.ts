// A note as a Word file (docs/specs/EDITOR.md §7.4): WordprocessingML written here, the ZIP in zip.ts. The order of the
// elements inside pPr, rPr, tcPr and the like is the schema's: Word refuses a file that has another.
import type { Node } from "@tiptap/pm/model";
import { TableMap } from "@tiptap/pm/tables";
import { safeLink } from "../editor/paste.ts";
import { nameOf } from "../editor/schema.ts";
import { fromBase64 } from "../editor/store.ts";
import type { Facts, Made } from "./export.ts";
import { COLOURS } from "./html.ts";
import { inSlices, Says } from "./says.ts";
import { zip } from "./zip.ts";

/** A4 with margins of 2.54 cm, in twentieths of a point. */
const PAGE = { width: 11906, height: 16838, margin: 1440 };
const TEXT_WIDTH = PAGE.width - 2 * PAGE.margin;
/** English Metric Units in a twentieth of a point and in a pixel. */
const EMU = { twip: 635, pixel: 9525 };
const W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"';
const HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n';
const REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";

// Characters that XML does not allow make the whole file unreadable.
// eslint-disable-next-line no-control-regex
const xml = (text: string) => text.toWellFormed().replace(/[\0-\x08\x0B\x0C\x0E-\x1F\uFFFE\uFFFF]/g, "").replace(/[&<>"]/g, (sign) => `&#${sign.charCodeAt(0)};`);
const run = (text: string, properties = "") =>
  `<w:r>${properties && `<w:rPr>${properties}</w:rPr>`}${text
    .split(/(\n|\t)/)
    .map((part) => (part === "\n" ? "<w:br/>" : part === "\t" ? "<w:tab/>" : part && `<w:t xml:space="preserve">${xml(part)}</w:t>`))
    .join("")}</w:r>`;

/** Where a block stands: what every paragraph in it gets. */
type Place = { indent: number; width: number; bar?: string; level: number };
type Para = { style?: string; number?: [id: number, level: number]; hanging?: number; align?: unknown; keep?: boolean };
/** Room for a deeper block: it moves in less where little is left, so that nothing gets narrower than half an inch. */
function narrowed(place: Place, by: number): Place {
  const step = Math.max(360, Math.min(by, place.width - 1440));
  return { ...place, indent: place.indent + step, width: Math.max(Math.min(place.width, 720), place.width - step) };
}
function paragraph(runs: string, place: Place, own: Para = {}): string {
  const align = own.align === "center" || own.align === "right" ? `<w:jc w:val="${own.align}"/>` : "";
  const properties = [
    own.style && `<w:pStyle w:val="${own.style}"/>`,
    own.keep && "<w:keepNext/>",
    own.number && `<w:numPr><w:ilvl w:val="${own.number[1]}"/><w:numId w:val="${own.number[0]}"/></w:numPr>`,
    place.bar && `<w:pBdr><w:left w:val="single" w:sz="18" w:space="8" w:color="${place.bar}"/></w:pBdr>`,
    (place.indent || own.hanging) && `<w:ind w:left="${place.indent}"${own.hanging ? ` w:hanging="${own.hanging}"` : ""}/>`,
    align,
  ]
    .filter(Boolean)
    .join("");
  return `<w:p>${properties && `<w:pPr>${properties}</w:pPr>`}${runs}</w:p>`;
}

const ORDERED = ["1", "a", "A", "i", "I"];
const FORMATS = ["decimal", "lowerLetter", "upperLetter", "lowerRoman", "upperRoman"];

class Writer {
  says: Says;
  links: string[] = [];
  media: [name: string, bytes: Uint8Array<ArrayBuffer>][] = [];
  /** One per numbered list, so that each counts from its own start. */
  numbers: { type: number; level: number; start: number }[] = [];
  pictures = 0;
  constructor(says: Says) {
    this.says = says;
  }
  link(href: string, runs: string): string {
    const address = safeLink(href);
    if (!address) {
      this.says.lost.add("links");
      return runs;
    }
    this.links.push(new URL(address).href);
    return `<w:hyperlink r:id="link${this.links.length}">${runs}</w:hyperlink>`;
  }
  inline(parent: Node, isBold = false): string {
    let out = "";
    let href: string | undefined;
    let inner = "";
    const flush = () => {
      out += href ? this.link(href, inner) : inner;
      inner = "";
    };
    parent.forEach((node) => {
      const marks = new Map(node.marks.map((mark) => [nameOf(mark.type.name), mark.attrs]));
      const address = marks.get("link")?.href;
      if (address !== href) {
        flush();
        href = address;
      }
      const ink = marks.get("textStyle")?.color;
      const highlight = marks.get("highlight");
      if ((ink && !COLOURS[ink]) || (highlight?.color && !COLOURS[highlight.color])) this.says.lost.add("look");
      const properties = [
        marks.has("code") ? '<w:rStyle w:val="CodeChar"/>' : address ? '<w:rStyle w:val="Hyperlink"/>' : "",
        isBold || marks.has("bold") ? "<w:b/>" : "",
        marks.has("italic") ? "<w:i/>" : "",
        marks.has("strike") ? "<w:strike/>" : "",
        COLOURS[ink] ? `<w:color w:val="${COLOURS[ink][0]}"/>` : "",
        marks.has("underline") ? '<w:u w:val="single"/>' : "",
        highlight ? `<w:shd w:val="clear" w:color="auto" w:fill="${(COLOURS[highlight.color] ?? COLOURS.yellow)[1]}"/>` : "",
        marks.has("superscript") ? '<w:vertAlign w:val="superscript"/>' : marks.has("subscript") ? '<w:vertAlign w:val="subscript"/>' : "",
      ].join("");
      if (node.isText) inner += run(node.text!, properties);
      else if (node.type.name === "hardBreak") inner += "<w:r><w:br/></w:r>";
      else if (node.type.name === "inlineMath") {
        this.says.lost.add("formulas");
        inner += run(node.attrs.latex, properties);
      } else inner += run(this.says.chip(node), properties);
    });
    flush();
    return out;
  }
  line(text: string, place: Place, own?: Para, properties = "") {
    return paragraph(run(text, properties), place, own);
  }

  image(node: Node, place: Place): string {
    const { attrs } = node;
    const picture = this.says.facts.picture?.(attrs.attachmentId);
    const caption = attrs.caption ? this.line(attrs.caption, place, { style: "Caption", align: attrs.textAlign }) : "";
    const found = picture?.url.match(/^data:image\/(png|jpeg|gif|bmp);base64,(.*)$/s);
    if (!found || !picture!.width || !picture!.height) return this.line([this.says.file(attrs.attachmentId, "image"), attrs.alt].filter(Boolean).join(": "), place) + caption;
    const id = ++this.pictures;
    this.media.push([`image${id}.${found[1]}`, Uint8Array.fromBase64?.(found[2]) ?? fromBase64(found[2])]);
    // A size of zero or less, and Word refuses the whole file.
    const most = Math.max(place.width, 300) * EMU.twip;
    let width = Math.min(attrs.width ? (most * attrs.width) / 100 : picture!.width * EMU.pixel, most);
    let height = (width * picture!.height) / picture!.width;
    // A tall picture stays on one page.
    const highest = (PAGE.height - 2 * PAGE.margin - 600) * EMU.twip;
    if (height > highest) [width, height] = [(width * highest) / height, highest];
    const size = `cx="${Math.round(Math.max(width, EMU.pixel))}" cy="${Math.round(Math.max(height, EMU.pixel))}"`;
    const drawing = `<w:r><w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent ${size}/><wp:docPr id="${id}" name="Picture ${id}" descr="${xml(attrs.alt ?? "")}"/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="${id}" name="image${id}.${found[1]}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="image${id}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext ${size}/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>`;
    return paragraph(drawing, place, { align: attrs.textAlign, keep: !!caption }) + caption;
  }

  /** `columns` in twentieths of a point; `cells` is one row after another, already written. */
  frame(columns: number[], rows: string, place: Place, isRuled = true): string {
    const sides = ["top", "left", "bottom", "right", "insideH", "insideV"].map((side) => `<w:${side} w:val="${isRuled || side === "insideH" ? "single" : "nil"}" w:sz="4" w:space="0" w:color="C9CBD2"/>`).join("");
    const sum = columns.reduce((all, width) => all + width, 0);
    return `<w:tbl><w:tblPr><w:tblW w:w="${sum}" w:type="dxa"/>${place.indent ? `<w:tblInd w:w="${place.indent}" w:type="dxa"/>` : ""}<w:tblBorders>${sides}</w:tblBorders><w:tblLayout w:type="fixed"/></w:tblPr><w:tblGrid>${columns.map((width) => `<w:gridCol w:w="${width}"/>`).join("")}</w:tblGrid>${rows}</w:tbl>`;
  }
  cell(width: number, properties: string, content: string) {
    // A cell ends with a paragraph.
    return `<w:tc><w:tcPr><w:tcW w:w="${width}" w:type="dxa"/>${properties}</w:tcPr>${content.endsWith("</w:p>") || content.endsWith("<w:p/>") ? content : `${content}<w:p/>`}</w:tc>`;
  }
  table(node: Node, place: Place): string {
    const map = TableMap.get(node);
    const wanted = new Array<number>(map.width).fill(0);
    node.descendants((cell, at) => {
      if (!/^table(Cell|Header)$/.test(cell.type.name)) return true;
      // Positions of the map count from inside the table.
      if (cell.attrs.colwidth) cell.attrs.colwidth.forEach((width: number, i: number) => (wanted[map.findCell(at).left + i] ||= width * 15));
      return false;
    });
    const most = Math.max(place.width, map.width * 300);
    const given = wanted.reduce((all, width) => all + width, 0);
    const open = wanted.filter((width) => !width).length;
    const share = open ? Math.max(600, (most - given) / open) : 0;
    const sum = given + share * open;
    const columns = wanted.map((width) => Math.floor((width || share) * Math.min(1, most / sum)));
    let rows = "";
    for (let row = 0; row < map.height; row++) {
      let cells = "";
      let isHead = true;
      for (let column = 0; column < map.width; ) {
        const at = map.map[row * map.width + column];
        if (!at) {
          cells += this.cell(columns[column], "", "<w:p/>");
          column++;
          continue;
        }
        const own = node.nodeAt(at)!;
        const rect = map.findCell(at);
        const span = rect.right - column;
        const width = columns.slice(column, rect.right).reduce((all, value) => all + value, 0);
        const isFirst = rect.top === row;
        const head = own.type.name === "tableHeader";
        isHead &&= head;
        const fill = COLOURS[own.attrs.background]?.[1] ?? (head ? "F4F4F6" : undefined);
        if (own.attrs.background && !COLOURS[own.attrs.background]) this.says.lost.add("look");
        const properties = `${span > 1 ? `<w:gridSpan w:val="${span}"/>` : ""}${rect.bottom - rect.top > 1 ? `<w:vMerge w:val="${isFirst ? "restart" : "continue"}"/>` : ""}${fill ? `<w:shd w:val="clear" w:color="auto" w:fill="${fill}"/>` : ""}`;
        const inside: Place = { indent: 0, width: Math.max(300, width - 200), level: 0 };
        let content = "";
        if (isFirst) content = own.content.content.map((child) => this.block(child, inside, { align: own.attrs.align, bold: head })).join("");
        cells += this.cell(width, properties, content);
        column = rect.right;
      }
      rows += `<w:tr>${isHead && row === 0 ? "<w:trPr><w:tblHeader/></w:trPr>" : ""}${cells}</w:tr>`;
    }
    // Word joins two tables that touch.
    return `${this.frame(columns, rows, place)}<w:p/>`;
  }

  list(node: Node, place: Place): string {
    const name = node.type.name;
    const level = Math.min(place.level, 8);
    const deeper = narrowed(place, 720);
    let number = 1; // bullets
    if (name === "orderedList") {
      this.numbers.push({ type: Math.max(0, ORDERED.indexOf(node.attrs.type)), level, start: node.attrs.start ?? 1 });
      number = this.numbers.length + 1;
    }
    const inside: Place = { ...deeper, level: place.level + 1 };
    return node.content.content
      .map((item) => {
        const own: Para = name === "taskList" ? { hanging: 360 } : { number: [number, level], hanging: 360 };
        const box = name === "taskList" ? run(item.attrs.checked ? "☒ " : "☐ ") : "";
        const [first, ...rest] = item.content.content;
        const isLine = first?.type.name === "paragraph";
        const head = paragraph(box + (isLine ? this.inline(first) : ""), inside, { ...own, align: first?.attrs.textAlign });
        return head + (isLine ? rest : item.content.content).map((child) => this.block(child, inside)).join("");
      })
      .join("");
  }

  block(node: Node, place: Place, cell: { align?: unknown; bold?: boolean } = {}): string {
    const { attrs } = node;
    const name = node.type.name;
    const children = (inside = place) => node.content.content.map((child) => this.block(child, inside)).join("");
    const inner = () => this.inline(node, cell.bold);
    const file = (id: string) => this.line(this.says.file(id, name), place, { style: "Caption" });
    switch (name) {
      case "paragraph":
        return paragraph(inner(), place, { align: attrs.textAlign ?? cell.align });
      case "heading":
        return paragraph(inner(), place, { style: `Heading${Math.min(Math.max(Number(attrs.level) || 1, 1), 3)}`, align: attrs.textAlign ?? cell.align });
      case "bulletList":
      case "orderedList":
      case "taskList":
        return this.list(node, place);
      case "details":
        this.says.lost.add("look"); // it no longer folds
        return paragraph(this.inline(node.child(0)), place, { style: "Heading4" }) + node.child(1).content.content.map((child) => this.block(child, place)).join("");
      case "callout":
      case "blockquote": {
        const inside = { ...narrowed(place, 360), bar: name === "callout" ? "3B6EF0" : "C9CBD2" };
        return (name === "callout" ? this.line(this.says.callout(attrs.kind), inside, { keep: true }, "<w:b/>") : "") + children(inside);
      }
      case "codeBlock":
        return this.line(node.textContent, place, { style: "Code" });
      case "blockMath":
        this.says.lost.add("formulas");
        return this.line(attrs.latex, place, { align: "center" });
      case "horizontalRule":
        return '<w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="6" w:space="1" w:color="C9CBD2"/></w:pBdr></w:pPr></w:p>';
      case "pageBreak":
        return '<w:p><w:r><w:br w:type="page"/></w:r></w:p>';
      case "table":
        return this.table(node, place);
      case "image":
        return this.image(node, place);
      case "fileAttachment":
      case "aiPageBlock":
      case "audioBlock":
        return file(attrs.attachmentId);
      case "recordingBlock":
        return file(attrs.transcriptId);
      case "embedBlock": {
        const { title, href } = this.says.embed(node);
        return paragraph(href ? this.link(href, run(title, '<w:rStyle w:val="Hyperlink"/>')) : run(title), place);
      }
      case "homeworkBlock": {
        const { done, title } = this.says.homework(node);
        const inside = narrowed(place, 720);
        return this.line(`${done ? "☒" : "☐"} ${title}`, inside, { hanging: 360 }) + children(inside);
      }
      case "cueBlock": {
        const left = Math.floor(place.width / 3);
        const right = place.width - left;
        const inside = (width: number): Place => ({ indent: 0, width: Math.max(300, width - 200), level: 0 });
        const prompt = paragraph(this.inline(node.child(0), true), inside(left));
        const notes = node.child(1).content.content.map((child) => this.block(child, inside(right))).join("");
        return `${this.frame([left, right], `<w:tr>${this.cell(left, "", prompt)}${this.cell(right, "", notes)}</w:tr>`, place, false)}<w:p/>`;
      }
      case "mindMapBlock":
        this.says.lost.add("blocks");
        return node.childCount ? children() : this.line(this.says.stand(node), place);
      default:
        return this.line(this.says.stand(node), place) + (node.isTextblock ? paragraph(inner(), place) : children());
    }
  }

  numbering(): string {
    const levels = (format: (level: number) => [string, string]) =>
      Array.from({ length: 9 }, (_, level) => `<w:lvl w:ilvl="${level}"><w:start w:val="1"/><w:numFmt w:val="${format(level)[0]}"/><w:lvlText w:val="${format(level)[1]}"/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="${720 * (level + 1)}" w:hanging="360"/></w:pPr></w:lvl>`).join("");
    const kinds = [levels((level) => ["bullet", "•◦▪"[level % 3]]), ...FORMATS.map((format) => levels((level) => [format, `%${level + 1}.`]))];
    return `${HEAD}<w:numbering ${W}>${kinds.map((kind, id) => `<w:abstractNum w:abstractNumId="${id}">${kind}</w:abstractNum>`).join("")}<w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>${this.numbers
      .map(({ type, level, start }, at) => `<w:num w:numId="${at + 2}"><w:abstractNumId w:val="${type + 1}"/><w:lvlOverride w:ilvl="${level}"><w:startOverride w:val="${start}"/></w:lvlOverride></w:num>`)
      .join("")}</w:numbering>`;
  }
}

const style = (id: string, name: string, paragraphs: string, runs: string) => `<w:style w:type="paragraph" w:styleId="${id}"><w:name w:val="${name}"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr>${paragraphs}</w:pPr><w:rPr>${runs}</w:rPr></w:style>`;
const character = (id: string, name: string, runs: string) => `<w:style w:type="character" w:styleId="${id}"><w:name w:val="${name}"/><w:rPr>${runs}</w:rPr></w:style>`;
const MONO = '<w:rFonts w:ascii="Consolas" w:hAnsi="Consolas" w:cs="Consolas"/>';
const heading = (level: number, size: number) => style(`Heading${level}`, `heading ${level}`, `<w:keepNext/><w:spacing w:before="240" w:after="120"/><w:outlineLvl w:val="${level - 1}"/>`, `<w:b/><w:sz w:val="${size}"/>`);
const STYLES = `${HEAD}<w:styles ${W}><w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:cs="Calibri"/><w:sz w:val="22"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="264" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults><w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style>${style("Title", "Title", '<w:spacing w:after="240"/>', '<w:b/><w:sz w:val="44"/>')}${heading(1, 32)}${heading(2, 28)}${heading(3, 24)}${heading(4, 22)}${style("Caption", "caption", "", '<w:color w:val="5B5E69"/><w:sz w:val="18"/>')}${style("Code", "Code", '<w:shd w:val="clear" w:color="auto" w:fill="F4F4F6"/><w:spacing w:line="240" w:lineRule="auto"/>', `${MONO}<w:sz w:val="19"/>`)}${character("CodeChar", "Code Char", MONO)}${character("Hyperlink", "Hyperlink", '<w:color w:val="0563C1"/><w:u w:val="single"/>')}</w:styles>`;

const TYPE = "application/vnd.openxmlformats-officedocument.wordprocessingml";
const relation = (id: string, type: string, target: string, isOutside = false) => `<Relationship Id="${id}" Type="${REL}/${type}" Target="${xml(target)}"${isOutside ? ' TargetMode="External"' : ""}/>`;
const relations = (all: string) => `${HEAD}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">${all}</Relationships>`;

/** The last look: a file that Word would refuse is not written. */
export function assertOpens(body: string, relations: string) {
  for (const [, size] of body.matchAll(/(?: c[xy]=|<w:(?:gridCol|tcW) w:w=)"([^"]*)"/g)) if (!(Number(size) > 0)) throw new Error(`A size of ${size} in the Word file`);
  const known = new Set(Array.from(relations.matchAll(/ Id="([^"]*)" /g), ([, id]) => id));
  for (const [, id] of body.matchAll(/ r:(?:id|embed)="([^"]*)"/g)) if (!known.has(id)) throw new Error(`No relation ${id} in the Word file`);
}

export async function toDocx(doc: Node, facts: Facts): Promise<Made> {
  const writer = new Writer(new Says(doc, facts));
  const place: Place = { indent: 0, width: TEXT_WIDTH, level: 0 };
  const title = facts.title ? writer.line(facts.title, place, { style: "Title" }) : "";
  const body = (await inSlices(doc, (node) => writer.block(node, place))).join("");
  const section = `<w:sectPr><w:pgSz w:w="${PAGE.width}" w:h="${PAGE.height}"/><w:pgMar w:top="${PAGE.margin}" w:right="${PAGE.margin}" w:bottom="${PAGE.margin}" w:left="${PAGE.margin}" w:header="708" w:footer="708" w:gutter="0"/></w:sectPr>`;
  const types = `${HEAD}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>${["png", "jpeg", "gif", "bmp"].map((kind) => `<Default Extension="${kind}" ContentType="image/${kind}"/>`).join("")}${["document.main", "styles", "numbering"]
    .map((part) => `<Override PartName="/word/${part.split(".")[0]}.xml" ContentType="${TYPE}.${part}+xml"/>`)
    .join("")}</Types>`;
  const document = `${HEAD}<w:document ${W}><w:body>${title}${body}${section}</w:body></w:document>`;
  const used = relations(
    relation("styles", "styles", "styles.xml") +
      relation("numbering", "numbering", "numbering.xml") +
      writer.links.map((href, at) => relation(`link${at + 1}`, "hyperlink", href, true)).join("") +
      writer.media.map(([name], at) => relation(`image${at + 1}`, "image", `media/${name}`)).join(""),
  );
  assertOpens(document, used);
  const data = await zip([
    ["[Content_Types].xml", types],
    ["_rels/.rels", relations(relation("document", "officeDocument", "word/document.xml"))],
    ["word/document.xml", document],
    ["word/styles.xml", STYLES],
    ["word/numbering.xml", writer.numbering()],
    ["word/_rels/document.xml.rels", used],
    ...writer.media.map(([name, bytes]): [string, Uint8Array<ArrayBuffer>] => [`word/media/${name}`, bytes]),
  ]);
  return { data, lost: [...writer.says.lost] };
}
