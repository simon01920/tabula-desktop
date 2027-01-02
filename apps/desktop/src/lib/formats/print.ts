// A note on paper, for the print dialog and for PDF (docs/specs/EDITOR.md §6): the page of the HTML export is put into the app's own
// page, in a shadow root that the app's styles do not reach, and everything else is hidden while it is printed.
import type { Node } from "@tiptap/pm/model";
import { RESERVED } from "../editor/schema.ts";
import type { Facts, Lost, Made } from "./export.ts";
import { toHtml } from "./html.ts";
import { MARGINS, type Sheet, SIZES } from "./paper.svelte.ts";

const ID = "on-paper";
/** Of the app's page. Nothing of it but the note is printed: no toolbar, menu, toast or dialog, whatever it is called. */
export const around = ({ size, margin }: Sheet) => `@page{size:${SIZES[size][0]}mm ${SIZES[size][1]}mm;margin:${MARGINS[margin]}mm;background:#fff}
#${ID}{display:none}
@media print{
html,body{display:block!important;position:static!important;width:auto!important;height:auto!important;min-height:0!important;margin:0!important;padding:0!important;overflow:visible!important;background:#fff!important;color-scheme:light!important}
body>*{display:none!important}
body>#${ID}{display:block!important}
}`;
/** Of the note, after the styles of the HTML export. `--tall`: what fits on one page. */
export const LAYOUT = `:host{all:initial;color:#000;color-scheme:light;font:11pt/1.5 system-ui,sans-serif;overflow-wrap:anywhere;-webkit-print-color-adjust:exact;print-color-adjust:exact}
main{max-width:none;margin:0;padding:0}
h1{margin-top:0}
h1,h2,h3,h4,summary{break-after:avoid}
h1,h2,h3,h4,summary,pre,figure,math[display=block],tr,thead,tbody,aside,li>p{break-inside:avoid}
thead{display:table-header-group}
img{max-height:calc(var(--tall) - 15mm);object-fit:contain}
.cue{padding:.5em 0}
.cue>div>:first-child{margin-top:0}
a{color:inherit}
.address{color:#444;font-size:.85em}
input{accent-color:#000}`;

/** What only paper needs of the exported page. */
export function forPaper(main: Element) {
  const page = main.ownerDocument;
  for (const link of main.querySelectorAll("a")) {
    const address = link.getAttribute("href")!.replace(/^mailto:/, "");
    // A website says its address itself, and so does a link that is one.
    if (link.parentElement!.textContent!.includes(address.replace(/^https?:\/\/|\/$/g, ""))) continue;
    link.after(Object.assign(page.createElement("span"), { className: "address", textContent: ` (${address})` }));
  }
  // Boxes that cannot be ticked are printed in a pale grey.
  for (const box of main.querySelectorAll("input")) box.disabled = false;
  for (const table of main.querySelectorAll("table")) {
    // Rows that a merged cell holds together become one part, which is not cut where it fits on a page.
    const parts: HTMLTableRowElement[][] = [];
    let end = 0;
    [...table.rows].forEach((row, at) => {
      if (at >= end) parts.push([]);
      parts.at(-1)!.push(row);
      end = Math.max(end, at + 1, ...[...row.cells].map((cell) => at + cell.rowSpan));
    });
    const isHead = parts.length > 1 && parts[0].every((row) => [...row.cells].every((cell) => cell.tagName === "TH"));
    table.replaceChildren(
      ...parts.map((rows, at) => {
        const part = page.createElement(isHead && !at ? "thead" : "tbody");
        part.append(...rows);
        return part;
      }),
    );
  }
}

const sheetOf = (text: string) => {
  const sheet = new CSSStyleSheet();
  sheet.replaceSync(text);
  return sheet;
};
/** What was put there last. Only one note is ever in the page. */
let remove: (() => void) | undefined;
async function put(html: string, sheet: Sheet) {
  remove?.();
  const exported = new DOMParser().parseFromString(html, "text/html");
  const main = exported.querySelector("main")!;
  forPaper(main);
  const host = Object.assign(document.createElement("div"), { id: ID, lang: exported.documentElement.lang });
  host.style.setProperty("--tall", `${SIZES[sheet.size][1] - 2 * MARGINS[sheet.margin]}mm`);
  const root = host.attachShadow({ mode: "open" });
  root.adoptedStyleSheets = [sheetOf(exported.querySelector("style")!.textContent!), sheetOf(LAYOUT)];
  const note = document.importNode(main, true);
  // The security policy takes no style from markup, only from code.
  for (const element of note.querySelectorAll<HTMLElement>("[style]")) {
    const style = element.getAttribute("style")!;
    element.removeAttribute("style");
    element.style.cssText = style;
  }
  root.append(note);
  const rules = sheetOf(around(sheet));
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, rules];
  document.body.append(host);
  const gone = (remove = () => {
    host.remove();
    document.adoptedStyleSheets = document.adoptedStyleSheets.filter((other) => other !== rules);
    if (remove === gone) remove = undefined;
  });
  // A picture that cannot be read leaves its place, as in the HTML export.
  await Promise.all([...note.querySelectorAll("img")].map((image) => image.decode().catch(() => {})));
  return gone;
}
const sides = ({ size, margin }: Sheet) => [...SIZES[size], MARGINS[margin]] as [number, number, number];

/** Opens the print dialog of the system. `open`: what Rust does of it. */
export async function print(doc: Node, facts: Facts, sheet: Sheet, open: (...sides: [number, number, number]) => Promise<boolean>): Promise<Made> {
  const made = await toHtml(doc, facts);
  const gone = await put(made.data as string, sheet);
  // Not on macOS, where nobody has seen yet when this event comes: there the page stays until the next one.
  if (!/Mac/.test(navigator.userAgent)) addEventListener("afterprint", gone, { once: true });
  if (!(await open(...sides(sheet)))) {
    gone();
    throw new Error("no print dialog");
  }
  return { data: "", lost: [] };
}

/** `make`: Rust gives the PDF as base64. The note may change meanwhile: what is printed is a copy. */
export async function toPdf(doc: Node, facts: Facts, sheet: Sheet, make: (...sides: [number, number, number]) => Promise<string | null>): Promise<Made> {
  const made = await toHtml(doc, facts);
  const gone = await put(made.data as string, sheet);
  const pdf = await make(...sides(sheet)).finally(gone);
  if (!pdf) throw new Error("no PDF");
  const blocks = new Set<string>();
  doc.descendants((node) => void blocks.add(node.type.name));
  const lost = new Set<Lost>(made.lost);
  if (!RESERVED.some((name) => blocks.has(name))) lost.delete("blocks"); // only websites: they have a name of their own here
  if (blocks.has("details")) lost.add("folding");
  if (blocks.has("embedBlock")) lost.add("live");
  return { data: Uint8Array.from(atob(pdf), (sign) => sign.charCodeAt(0)), lost: [...lost] };
}
