// Formulas on paper (docs/specs/EDITOR.md §6): what cannot be scrolled there must fit. MathML has no line breaks in the web view.

/** Smaller than this share of its size a formula is hard to read: the closing message says so. */
const SMALL = 0.5;
/** A line may end before these, when they stand between two things at the top of a formula, and after a comma. */
const BREAKS = /^[+\-−±∓=<>≤≥≠≈≡∼⇒⇔→←↔⇌]$/;
/** What is in large brackets is broken like the rest: they are then as tall as what stands beside them. */
const flat = (items: Iterable<Element>): Element[] => [...items].flatMap((item) => (item.tagName === "mrow" ? flat(item.children) : [item]));
const CLOSING = /^[)\]}|!′]$/;

/** One formula as pieces, one after another, between which a line may end. Empty: it has no such place. */
export function pieces(math: Element): Element[] {
  let row = math.querySelector("mrow");
  /** What is around the row, such as a colour: every piece gets it. */
  const around: Element[] = [];
  while (row?.children.length === 1 && /^(mrow|mstyle)$/.test(row.children[0].tagName)) around.push((row = row.children[0] as MathMLElement));
  const parts: Element[][] = [[]];
  for (const item of flat(row?.children ?? [])) {
    const before = parts.at(-1)!.at(-1);
    const isBetween = before && (before.tagName !== "mo" || CLOSING.test(before.textContent!));
    if ((isBetween && item.tagName === "mo" && BREAKS.test(item.textContent!)) || /^[,;]$/.test(before?.textContent ?? "")) parts.push([]);
    parts.at(-1)!.push(item);
  }
  if (parts.length < 2) return [];
  return parts.map((items, at) => {
    const piece = math.cloneNode(false) as Element;
    piece.removeAttribute("display");
    if (math.getAttribute("display") === "block") piece.setAttribute("displaystyle", "true");
    let inner = piece;
    for (const element of around) inner = inner.appendChild(element.cloneNode(false) as Element);
    const own = inner.appendChild(row!.cloneNode(false) as Element);
    own.append(...items.map((item) => item.cloneNode(true)));
    // At the start of a row it would be a sign of one number, with no room after it.
    if (at && BREAKS.test(items[0].textContent!)) own.children[0].setAttribute("form", "infix");
    return piece;
  });
}

/** Breaks the formulas that are wider than their place, and makes smaller what is still too wide. True: some are very small now. */
// shortcut: the further lines are centred and do not line up at "="; do that if students ask for it.
export function fitFormulas(note: HTMLElement): boolean {
  const room = note.clientWidth + 1;
  /** From its first sign to its last: the boxes around them end where the page does, whatever is in them. */
  const widthOf = (math: Element) => {
    const signs = [...math.querySelectorAll("mi, mo, mn, mtext, mspace")].map((sign) => sign.getBoundingClientRect());
    return signs.reduce((most, box) => Math.max(most, box.right), -Infinity) - signs.reduce((least, box) => Math.min(least, box.left), Infinity);
  };
  const ratio = (math: Element) => {
    const place = math.closest<HTMLElement>("p, h1, h2, h3, h4, li, summary, td, th, .formula, blockquote, aside, details, .cue > div, main")!;
    const { paddingLeft, paddingRight } = getComputedStyle(place);
    const width = widthOf(math);
    const share = (place.clientWidth - parseFloat(paddingLeft) - parseFloat(paddingRight) + 1) / width;
    // A cell may also grow with what is in it, and the table then leaves the page.
    const table = math.closest("table")?.getBoundingClientRect().width ?? 0;
    return table > room && share < 1.25 ? Math.min(share, room / table) : share;
  };
  const maths = [...note.querySelectorAll("math")];
  const wide = maths.filter((math) => ratio(math) < 1);
  const rest: Element[] = [];
  for (const math of wide) {
    const lines = pieces(math);
    if (!lines.length) {
      rest.push(math);
      continue;
    }
    const holder = note.ownerDocument.createElement("span");
    holder.className = math.getAttribute("display") === "block" ? "formula" : "";
    holder.append(...lines.flatMap((line) => [line, note.ownerDocument.createElement("wbr")]));
    math.replaceWith(holder);
    rest.push(...lines);
  }
  let isSmall = false;
  const sizes = new Map<Element, number>();
  // In a table the words take room too, so one step is not enough there.
  for (let step = 0; step < 6; step++) {
    const still = rest.map((math) => [math, ratio(math)] as const).filter(([, share]) => share < 1);
    if (!still.length) break;
    for (const [math, share] of still) {
      const size = (sizes.get(math) ?? 1) * share * 0.98;
      sizes.set(math, size);
      (math as MathMLElement).style.fontSize = `${size * 100}%`;
      isSmall ||= size < SMALL;
    }
  }
  return isSmall;
}
