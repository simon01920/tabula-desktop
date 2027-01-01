// What comes in from other apps (EDITOR §8 H6, SECURITY §5 and §6). Everything is rebuilt from a list of what is allowed; the rest falls away.

const LONGEST = 4_096;
const DEEPEST = 60;

/** The address when it may be stored and opened: https and mailto only. */
export function safeLink(href: string | null | undefined): string | null {
  if (!href || href.length > LONGEST) return null;
  try {
    const url = new URL(href.trim());
    if (url.protocol === "https:") [url.username, url.password] = ["", ""]; // "https://bank.example@evil.example" is evil.example
    return (url.protocol === "https:" && url.hostname) || url.protocol === "mailto:" ? (url.href.length > LONGEST ? null : url.href) : null;
  } catch {
    return null;
  }
}

/** With everything inside them. */
const GONE = new Set("script style iframe frame object embed svg math template noscript head title meta link base video audio canvas button select textarea input img picture source map dialog slot xml".split(" "));
const SAME = new Set("p h1 h2 h3 ul ol li blockquote pre hr br strong em u s sub sup details summary div table thead tbody tfoot tr td th code".split(" "));
const OTHER: Record<string, string> = { h4: "h3", h5: "h3", h6: "h3", b: "strong", i: "em", strike: "s", del: "s", ins: "u", section: "div", article: "div", main: "div", header: "div", footer: "div", aside: "div", figure: "div", figcaption: "p", address: "div", dt: "p", dd: "p", center: "div" };

/** Formatting that Word, Google Docs and browsers write as styles instead of elements. */
function marksOf(style: CSSStyleDeclaration, tag: string): string[] {
  const line = `${style.textDecoration} ${style.textDecorationLine}`;
  const heavy = /^(bold|bolder|[6-9]00)$/.test(style.fontWeight) && !/^h\d$|^th$/.test(tag);
  return [heavy && "strong", style.fontStyle === "italic" && "em", /underline/.test(line) && tag !== "a" && "u", /line-through/.test(line) && "s", style.verticalAlign === "super" && "sup", style.verticalAlign === "sub" && "sub"].filter((name) => typeof name === "string");
}
const wordLevel = (element: Element) => Number(/mso-list:[^;]*\blevel(\d+)/i.exec(element.getAttribute("style") ?? "")?.[1] ?? 0);

/** Word writes a list as paragraphs with a bullet character in front. */
function wordLists(root: Element) {
  for (const first of [...root.querySelectorAll<HTMLElement>("p")]) {
    if (!first.isConnected || !wordLevel(first)) continue;
    const lists: Element[] = [];
    let next: Element | null = first;
    const place = first.ownerDocument.createElement("div");
    first.before(place);
    while (next && wordLevel(next)) {
      const item: Element = next;
      next = item.nextElementSibling;
      const sign = [...item.querySelectorAll("span")].find((span) => /mso-list:\s*ignore/i.test(span.getAttribute("style") ?? ""));
      const isNumbered = /^[\s(]*[\da-z]{1,4}[.)]/i.test(sign?.textContent ?? "");
      sign?.remove();
      const level = Math.min(wordLevel(item), lists.length + 1);
      lists.length = Math.min(lists.length, level);
      if (lists.length < level) {
        const list = item.ownerDocument.createElement(isNumbered ? "ol" : "ul");
        (lists.at(-1)?.lastElementChild ?? place).append(list);
        lists.push(list);
      }
      const entry = item.ownerDocument.createElement("li");
      entry.append(...item.childNodes);
      lists.at(-1)!.append(entry);
      item.remove();
    }
  }
}

function clean(from: Node, to: Node, doc: Document, depth: number) {
  for (const child of from.childNodes) {
    if (child.nodeType === 3) {
      to.appendChild(doc.createTextNode(child.textContent ?? ""));
      continue;
    }
    if (child.nodeType !== 1) continue; // comments, where Word keeps its conditions
    const element = child as HTMLElement;
    const name = element.localName;
    if (name === "img") {
      // Never fetched. Its description is all that can be kept.
      const alt = element.getAttribute("alt")?.trim();
      if (alt) to.appendChild(doc.createTextNode(alt));
      continue;
    }
    if (GONE.has(name) || /^[wvm]:/.test(name) || /mso-hide:\s*all|display:\s*none/i.test(element.getAttribute("style") ?? "")) continue;
    if (depth > DEEPEST) {
      to.appendChild(doc.createTextNode(element.textContent ?? ""));
      continue;
    }
    let into = to;
    const add = (tag: string) => (into = into.appendChild(doc.createElement(tag))) as HTMLElement;
    const style = element.style as CSSStyleDeclaration | undefined;
    // Google Docs wraps everything in a <b> that is not bold.
    let tag = SAME.has(name) ? name : OTHER[name];
    if (tag === "strong" && /^(normal|[1-5]00)$/.test(style?.fontWeight ?? "")) tag = "";
    // No table in a cell, and no row or cell without its table.
    const parent = (to as Element).localName;
    if (tag === "table" ? (to as Element).closest("td, th") : { tr: !/^t(able|head|body|foot)$/.test(parent), td: parent !== "tr", th: parent !== "tr", thead: parent !== "table", tbody: parent !== "table", tfoot: parent !== "table" }[tag]) tag = "div";
    if (name === "a") {
      const href = safeLink(element.getAttribute("href"));
      if (href) add("a").setAttribute("href", href);
    } else if (tag) {
      const made = add(tag);
      if (tag === "ol" && /^\d{1,6}$/.test(element.getAttribute("start") ?? "")) made.setAttribute("start", element.getAttribute("start")!);
      if (tag === "td" || tag === "th") {
        for (const span of ["colspan", "rowspan"]) {
          const value = Math.min(64, Number(element.getAttribute(span)));
          if (value > 1) made.setAttribute(span, String(Math.floor(value)));
        }
      }
      if (/^(p|h\d)$/.test(tag) && /^(left|center|right)$/.test(style?.textAlign ?? "")) made.style.textAlign = style!.textAlign;
      if (tag === "li") {
        const box = element.querySelector<HTMLInputElement>(":scope > input[type=checkbox], :scope > p > input[type=checkbox], :scope > label > input[type=checkbox]");
        if (box) {
          made.dataset.type = "taskItem";
          made.dataset.checked = String(box.hasAttribute("checked"));
          (to as HTMLElement).dataset.type = "taskList";
          add("div"); // the schema reads the text of a to-do from the first one
        }
      }
    }
    if (style) for (const mark of marksOf(style, tag || name)) add(mark);
    clean(element, into, doc, depth + 1);
  }
}

/** Safe HTML of the few elements and attributes that the note's schema reads. Loads and runs nothing. */
export function sanitise(html: string): string {
  // Half an emoji would make two devices differ (EDITOR §8 H11).
  const source = new DOMParser().parseFromString(html.toWellFormed(), "text/html");
  wordLists(source.body);
  const out = document.implementation.createHTMLDocument("");
  clean(source.body, out.body, out, 0);
  return out.body.innerHTML;
}
