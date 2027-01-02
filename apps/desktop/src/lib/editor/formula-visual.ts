// SPDX-License-Identifier: AGPL-3.0-only
// The visual formula field: MathLive, set up for this app, and how a formula goes into it and comes out as LaTeX.
import katex from "katex";
import "katex/contrib/mhchem";
import type { MathfieldElement } from "mathlive";
import type { Piece } from "./formula-input.ts";
import { LONGEST, mathOptions } from "./schema.ts";

/** What a student types for a function gets its upright name; every other letter stays the letter that was typed. */
const names = "sin cos tan cot sec csc arcsin arccos arctan sinh cosh tanh ln log lg exp min max";
const shortcuts = {
  ...Object.fromEntries(names.split(" ").map((name) => [name, `\\${name}`])),
  ...Object.fromEntries(["tg", "cotg", "arctg"].map((name) => [name, `\\operatorname{${name}}`])),
  // By the character, not by the key: on a Slovak or German keyboard the slash is not where MathLive looks for it.
  "/": "\\frac{#@}{#?}",
  "*": "\\cdot", "+-": "\\pm", "<=": "\\leq", ">=": "\\geq", "!=": "\\neq", "->": "\\to", "%": "\\%", "&": "\\&", $: "\\$", "#": "\\#", "~": "\\sim",
};
const sheet = typeof CSSStyleSheet === "undefined" ? undefined : new CSSStyleSheet();
/** The drawing's look, where MathLive offers no variable: dashed boxes for empty places, and a caret that stands still when nothing may move. */
const look = `
  .ML__content { justify-content: safe center; padding: 4px 6px; }
  [data-place] { display: inline-block; min-width: 0.8em; color: transparent !important; box-shadow: none; outline: 1.5px dashed var(--edge); outline-offset: -2px; border-radius: 5px; }
  .ML__focused [data-place].ML__selected { outline-color: var(--btn); }
  .ML__caret::after, .ML__text-caret::after { animation-name: var(--caret-blink, ML__caret-blink); }`;

/** Under this name MathLive's styles wait to be set. New at each start, so that no formula can write it. */
const STYLE = `data-${crypto.randomUUID()}`;
/**
 * MathLive's markup, ready for the policy. `\htmlData` lets a formula write `data-` attributes, `\cssId` and `\href` others:
 * all of them go first. Only then is MathLive's own `style` renamed. It escapes `<`, `>` and quotes in text and values.
 */
const markupOf = (html: string) =>
  html
    .replace(/<[a-z][^>]*>/gi, (tag) => tag.replace(/\s(data-(?!atom-id[\s=])|href|id)[^\s=>]*(=("[^"]*"|'[^']*'|[^\s>]*))?(?=[\s>/])/gi, "").replace(/\sstyle=/, ` ${STYLE}=`))
    .replace(/(<span[^<>]*)>▢</g, "$1 data-place>▢<");

/**
 * Puts a field into the page. The content security policy refuses `style` attributes in markup, and MathLive places its
 * boxes with them; styles set by script are allowed. So its markup carries them under another name, and they are set here.
 */
export async function createField(holder: HTMLElement, label: string, language = "en"): Promise<MathfieldElement> {
  const { MathfieldElement } = await import("mathlive");
  // KaTeX's fonts are already in the page, under the names that MathLive asks for. No sounds.
  MathfieldElement.fontsDirectory = null;
  MathfieldElement.soundsDirectory = null;
  MathfieldElement.createHTML = markupOf;
  // "3,5" is one number where the comma is the decimal sign, so `3,5/2` is a fraction of it.
  MathfieldElement.decimalSeparator = (1.5).toLocaleString(language).includes(",") ? "," : ".";
  const field = new MathfieldElement();
  field.ariaLabel = label;
  field.mathVirtualKeyboardPolicy = "manual";
  holder.replaceChildren(field);
  const root = field.shadowRoot!;
  const content = root.querySelector("[part=content]")!;
  const markup = Object.getOwnPropertyDescriptor(Element.prototype, "innerHTML")!;
  Object.defineProperty(content, "innerHTML", {
    get: markup.get,
    set(html: string) {
      markup.set!.call(this, html);
      for (const part of content.querySelectorAll<HTMLElement>(`[${STYLE}]`)) part.style.cssText = part.getAttribute(STYLE)!;
    },
  });
  if (sheet) {
    sheet.replaceSync(look);
    root.adoptedStyleSheets.push(sheet);
  }
  field.menuItems = [];
  field.popoverPolicy = "off";
  field.environmentPopoverPolicy = "off";
  field.smartSuperscript = false;
  field.inlineShortcuts = shortcuts;
  // Moving and deleting only. Left out: the LaTeX mode behind `\` and Escape, the menus, and everything bound to a letter's
  // place on an English keyboard (Ctrl+Z would be redo on a Slovak one; VisualField does undo).
  field.keybindings = [...field.keybindings.filter(({ key, command }) => /(left|right|up|down|\[(Arrow|Home|End|Backspace|Delete|Page)\w*\])$/i.test(key) && !/latex|suggestion/i.test(String(command))), { key: "ctrl+a", command: "selectAll" }, { key: "cmd+a", command: "selectAll" }];
  return field;
}

/** Commands that reach out of the formula. KaTeX refuses them here (`trust: false`), so they never stay in the field either. */
const isForbidden = (latex: string) => /\\(html[A-Z]\w*|href|url|includegraphics|class|cssId|style)(?![a-zA-Z])/.test(latex);
/** Not public, so held to the pinned version by the tests: the parsed pieces of a formula, and where a step of undo ends. */
const inside = (field: MathfieldElement) => (field as unknown as { _mathfield: { model: { atoms: readonly { command?: string }[] }; stopCoalescingUndo(): void } })._mathfield;
/**
 * The same, by what MathLive understood and not by how it was written (`\csname htmlData\endcsname`, `^^5chtmlData`): its parsed
 * pieces, also those inside chemistry.
 */
export const reachesOut = (field: MathfieldElement) =>
  inside(field).model.atoms.some(({ command }) => isForbidden(command ?? "")) || isForbidden(read(field));
/** MathLive takes back two insertions of the same kind as one step; this ends the first. */
export function put(field: MathfieldElement, latex: string, options?: Parameters<MathfieldElement["insert"]>[1]) {
  inside(field).stopCoalescingUndo();
  field.insert(latex, options);
}
/** MathLive leaves any place at a space. That helps after a power or an index (`x^2 + 1`); in `(a + b)` or a fraction a space does nothing. */
export const isIdleSpace = (field: MathfieldElement) => field.mode === "math" && !["power", "index"].includes(pieceAt(field) ?? "");
/** A comma after a digit is a decimal one until something other than a digit follows: in `(3, 5)` and `f(3, x)` it stands between two. */
export function endNumber(field: MathfieldElement) {
  const at = field.position;
  if (!field.selectionIsCollapsed || field.getElementInfo(at)?.latex !== "{,}") return;
  let from = at - 1;
  while ((field.getElementInfo(from)?.depth ?? 0) > (field.getElementInfo(at)?.depth ?? 0)) from--; // the comma lies inside its braces
  field.selection = { ranges: [[from, at]], direction: "none" };
  field.insert(",", { format: "latex" });
}
/** LaTeX or plain text from the clipboard, in place of the selection. What is returned says why nothing was changed. */
export function paste(field: MathfieldElement, text: string): string | undefined {
  // Before it is read at all: MathLive needs half a minute for three times as much.
  if (text.length > LONGEST) return "editor.formula.long";
  // `#` and a sign after it would take in the field's own content.
  const latex = text.trim().replace(/^(\$\$?|\\\[|\\\()([^]*?)(\$\$?|\\\]|\\\))$/, "$2").replace(/(?<!\\)#/g, "\\#");
  // Read by a field of its own first, which is gone before anything is drawn: nothing to undo, nothing for redo to bring back.
  const trial = new (field.constructor as new () => MathfieldElement)();
  document.body.append(trial);
  try {
    trial.insert(latex, { format: "auto" });
    if (reachesOut(trial)) return "editor.formula.blocked";
  } catch {
    return "editor.formula.deep"; // nested too deeply for MathLive
  } finally {
    trial.remove();
  }
  put(field, latex, { format: "auto" });
  if (!reachesOut(field)) return undefined;
  field.executeCommand("undo");
  return "editor.formula.blocked";
}
/** What KaTeX draws, without how the LaTeX was written: `x^2` and `x^{2}` are the same. Undefined: it cannot be drawn. */
function drawn(latex: string) {
  if (isForbidden(latex)) return undefined;
  try {
    return katex
      .renderToString(latex, { ...mathOptions, strict: false, output: "html", displayMode: true })
      .replace(/<span class="([^"]*)"( style="[^"]*")?[^>]*>/g, (_, names: string, style = "") => `<${names.split(" ").filter((name, _, all) => (all.includes("mtight") ? !/^m(op|bin|rel|open|close|punct|inner)$/.test(name) : true) && /^(math|text|bold|amsrm|m(op|bin|rel|open|close|punct|inner)$|size|delim|hline|cancel|fbox)/.test(name)).join(" ")}${style}>`)
      .replace(/<\/span>|<>|\u200b/g, "");
  } catch {
    return undefined;
  }
}

/** The LaTeX of the field, in the form that the buttons of the LaTeX tab write. Empty places are empty braces. */
export const read = (field: MathfieldElement) =>
  field
    .getValue("latex-expanded") // not "latex": that gives back what was put in, unread
    .replace(/\{\\placeholder\{\}\}|\\placeholder\{\}/g, "{}")
    .replace(/\\([dt]?frac|binom)(\d)(\d)/g, "\\$1{$2}{$3}")
    .replace(/\\sqrt(\d)/g, "\\sqrt{$1}")
    .replace(/\^\{\\doubleprime\}/g, "''")
    .replace(/(\^\{\\prime\})+/g, (all) => "'".repeat(all.length / 8))
    .replace(/(?<!\\)([_^])([0-9a-zA-Z])/g, "$1{$2}")
    .replace(/\\operatorname\{\\mathrm\{(\w+)\}\}/g, "\\operatorname{$1}");

/** Shows a formula in a new field. False when the field would change or lose something: then it must not be edited there. */
export function show(field: MathfieldElement, latex: string): boolean {
  const before = drawn(latex);
  if (latex.trim() && before === undefined) return false;
  // Empty braces become places that can be seen and reached; not in chemistry and text, nor as the nothing before an index.
  const places = latex.replace(/\{\}(?![_^])/g, (empty, at: number) => (/\\(ce|pu|text\w*)$/.test(latex.slice(0, at)) ? empty : "{\\placeholder{}}")).replaceAll("\\sqrt[]", "\\sqrt[\\placeholder{}]");
  field.setValue(places, { silenceNotifications: true });
  if (!reachesOut(field) && !field.errors.length && drawn(read(field)) === (before ?? drawn(""))) return true;
  field.setValue("", { silenceNotifications: true });
  return false;
}

/** A button's piece: a selection becomes the argument it is for, and the caret goes into the first empty place. */
export function insert(field: MathfieldElement, { tex, into = 0, base }: Piece) {
  const [from, to] = field.selection.ranges[0];
  const isEmpty = from === to || field.getValue(from, to, "latex-without-placeholders") === "";
  let slot = 0;
  const filled = tex.replace(/#/g, () => (slot++ === into && !base && !isEmpty ? "#0" : "#?"));
  put(field, base ? (isEmpty ? "#@" : to - from === 1 ? "#0" : "{#0}") + filled : filled, { selectionMode: "placeholder" });
}

/** `start` and `end`: its first and last caret position. `from` and `at`: what Tab selects. `isBlank`: only a dashed box. */
type Place = { start: number; end: number; from: number; at: number; isBlank: boolean };
/** The places of the formula. One with others inside it is entered at its start, any other at its end, a blank one as a whole. */
function places(field: MathfieldElement) {
  const all = Array.from({ length: field.lastOffset + 1 }, (_, at) => ({ depth: 0, latex: "", ...field.getElementInfo(at) }));
  // Chemistry and a decimal comma are one piece each: nothing stops inside them.
  const locked = new Set<number>();
  all.forEach(({ depth, latex }, at) => {
    if (latex.startsWith("\\ce") || latex === "{,}") for (let i = at - 1; i >= 0 && all[i].depth > depth; i--) locked.add(i);
  });
  const found: Place[] = [];
  all.forEach(({ depth, latex }, start) => {
    if (locked.has(start)) return;
    const isBlank = (at: number) => all[at]?.latex === "\\placeholder{}";
    if (isBlank(start)) found.push({ start: start - 1, end: start, from: start - 1, at: start, isBlank: true });
    if (latex || !depth) return;
    let end = start;
    while (end < all.length - 1 && all[end + 1].depth >= depth && (all[end + 1].depth > depth || all[end + 1].latex)) end++;
    if (end === start + 1 && isBlank(end)) return; // the same place once more
    const at = all.slice(start, end + 1).some((part, i) => (part.depth > depth && !locked.has(start + i)) || isBlank(start + i)) ? start : end;
    found.push({ start, end, from: at, at, isBlank: false });
  });
  return found.sort((a, b) => a.at - b.at);
}
/** The innermost place the caret is in. Undefined on the line of the formula itself. */
export const placeAt = (field: MathfieldElement) =>
  places(field).filter(({ start, end }) => start <= field.position && field.position <= end).sort((a, b) => a.start - b.start || b.end - a.end).at(-1);
const starts = { "\\frac": "fraction", "\\sqrt[": "root", "\\sqrt": "sqrt", "\\left": "brackets", "\\sum": "sum", "\\int": "integral", "\\lim": "limit", "\\overrightarrow": "vector", "\\begin": "matrix" };
/** The name of the button whose piece the caret is in. */
export function pieceAt(field: MathfieldElement): string | undefined {
  const at = placeAt(field);
  if (!at) return undefined;
  const depth = (offset: number) => field.getElementInfo(offset)?.depth ?? 0;
  let whole = at.end + 1;
  while (whole <= field.lastOffset && depth(whole) >= depth(at.end)) whole++;
  const latex = field.getElementInfo(whole)?.latex ?? "";
  const name = Object.entries(starts).find(([start]) => latex.startsWith(start))?.[1];
  // A power and an index at once: the power is the last of the two places.
  return name ?? (/^(\\\w+\{\})?[_^]/.test(latex) ? (latex.includes("^") && whole === at.end + 1 ? "power" : "index") : undefined);
}
/** Tab: into the next place or the one before. False when there is none, and Tab leaves the field. */
export function toNextPlace(field: MathfieldElement, back = false): boolean {
  const all = places(field);
  const inside = placeAt(field);
  const next = back ? all.findLast(({ at }) => at < (inside?.start ?? field.position)) : all.find(({ at }) => at > field.position);
  if (!next) return false;
  field.selection = { ranges: [[next.from, next.at]], direction: "none" };
  return true;
}
