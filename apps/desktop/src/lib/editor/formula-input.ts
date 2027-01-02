// SPDX-License-Identifier: AGPL-3.0-only
// What the formula box's buttons and Tab do to the LaTeX: text and selection in, text and selection out.

export type Edit = { text: string; from: number; to: number };

/**
 * `#` is a slot to write in. A selection goes into slot `into`, and the caret into the first slot still empty.
 * `base`: a selection stays in front, as what the power or index belongs to.
 */
export type Piece = { tex: string; into?: number; base?: boolean };

export const structures = [
  { name: "fraction", icon: "\\frac{a}{b}", tex: "\\frac{#}{#}" },
  { name: "power", icon: "x^2", tex: "^{#}", base: true },
  { name: "index", icon: "x_1", tex: "_{#}", base: true },
  { name: "sqrt", icon: "\\sqrt{x}", tex: "\\sqrt{#}" },
  { name: "root", icon: "\\sqrt[n]{x}", tex: "\\sqrt[#]{#}", into: 1 },
  { name: "brackets", icon: "(\\,)", tex: "\\left({#}\\right)" },
  { name: "sum", icon: "\\Sigma", tex: "\\sum_{#}^{#} {#}", into: 2 },
  { name: "integral", icon: "\\int", tex: "\\int_{#}^{#} # \\, dx", into: 2 },
  { name: "limit", icon: "\\lim", tex: "\\lim_{x \\to {#}} {#}", into: 1 },
  // Not \vec: its short arrow does not reach over two letters, as in the vector from A to B.
  { name: "vector", icon: "\\overrightarrow{v}", tex: "\\overrightarrow{#}" },
  { name: "matrix", icon: "\\left[\\begin{smallmatrix}\\cdot&\\cdot\\\\\\cdot&\\cdot\\end{smallmatrix}\\right]", tex: "\\begin{pmatrix} {#} & {#} \\\\ {#} & {#} \\end{pmatrix}" },
  { name: "chemistry", icon: "\\ce{H2O}", tex: "\\ce{#}" },
] satisfies (Piece & { name: string; icon: string })[];

/** A symbol: what is shown, its name (the key `editor.formula.symbol.<name>`) or a Greek letter's own, and its LaTeX. */
type Symbol = [shown: string, name: string, tex: string];
const greek = (pairs: string): Symbol[] => pairs.split(" ").map((pair) => [pair[0], "", `\\${pair.slice(1)}`]);

export const groups: Record<"basic" | "greek" | "sets" | "arrows" | "geometry", Symbol[]> = {
  basic: [["±", "plusMinus", "\\pm"], ["×", "times", "\\times"], ["÷", "divide", "\\div"], ["·", "dot", "\\cdot"], ["≠", "notEqual", "\\neq"], ["≤", "atMost", "\\leq"], ["≥", "atLeast", "\\geq"], ["≈", "approximately", "\\approx"], ["∞", "infinity", "\\infty"], ["π", "", "\\pi"], ["°", "degree", "^{\\circ}"], ["%", "percent", "\\%"]],
  greek: greek("αalpha βbeta γgamma δdelta εvarepsilon θtheta λlambda μmu πpi ρrho σsigma τtau φvarphi ωomega ΔDelta ΣSigma ΦPhi ΩOmega"),
  sets: [["∈", "in", "\\in"], ["∉", "notIn", "\\notin"], ["⊂", "subset", "\\subset"], ["⊆", "subsetEqual", "\\subseteq"], ["∪", "union", "\\cup"], ["∩", "intersection", "\\cap"], ["∖", "setMinus", "\\setminus"], ["∅", "emptySet", "\\emptyset"], ["ℕ", "naturals", "\\mathbb{N}"], ["ℤ", "integers", "\\mathbb{Z}"], ["ℚ", "rationals", "\\mathbb{Q}"], ["ℝ", "reals", "\\mathbb{R}"], ["∀", "forAll", "\\forall"], ["∃", "exists", "\\exists"]],
  arrows: [["→", "to", "\\to"], ["←", "from", "\\leftarrow"], ["↔", "both", "\\leftrightarrow"], ["⇒", "implies", "\\Rightarrow"], ["⇔", "iff", "\\Leftrightarrow"], ["↦", "mapsTo", "\\mapsto"], ["⇌", "equilibrium", "\\rightleftharpoons"]],
  geometry: [["∠", "angle", "\\angle"], ["△", "triangle", "\\triangle"], ["⊥", "perpendicular", "\\perp"], ["∥", "parallel", "\\parallel"], ["≅", "congruent", "\\cong"], ["∼", "similar", "\\sim"], ["°", "degree", "^{\\circ}"]],
};

export function insertPiece({ text, from, to }: Edit, { tex, into = 0, base }: Piece): Edit {
  let chosen = text.slice(from, to);
  const parts = tex.split("#");
  let out = "";
  if (base && chosen) {
    out = /^(\\[a-zA-Z]+|.)$/.test(chosen) ? chosen : `{${chosen}}`;
    chosen = "";
  }
  let caret = -1;
  out += parts[0];
  for (let slot = 0; slot < parts.length - 1; slot++) {
    const filled = slot === into ? chosen : "";
    if (!filled && caret < 0) caret = out.length;
    out += filled + parts[slot + 1];
  }
  const at = from + (caret < 0 ? out.length : caret);
  return { text: text.slice(0, from) + out + text.slice(to), from: at, to: at };
}

export function insertSymbol({ text, from, to }: Edit, tex: string): Edit {
  // Always its own space: what is typed next must not join the name (`\pi` then `r` would be `\pir`).
  const piece = /\\[a-zA-Z]+$/.test(tex) ? `${tex} ` : tex;
  return { text: text.slice(0, from) + piece + text.slice(to), from: from + piece.length, to: from + piece.length };
}

/** The pairs of braces and brackets of a formula, by where they open. Not `\{`, and not the name of an environment. */
function pairs(text: string) {
  const found: { open: number; close: number }[] = [];
  const open: number[] = [];
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c === "\\") {
      const name = /^\\(begin|end)\{[^{}]*\}/.exec(text.slice(i));
      i += name ? name[0].length - 1 : 1;
    } else if (c === "{" || (c === "[" && /\\sqrt$/.test(text.slice(0, i)))) open.push(i);
    else if ((c === "}" || (c === "]" && text[open.at(-1)!] === "[")) && open.length) found.push({ open: open.pop()!, close: i });
  }
  return found.sort((a, b) => a.open - b.open);
}

/** Where Tab goes: into the next pair (or the one before), or before the `\,` of an integral. Undefined: Tab leaves the field. */
export function nextStop(text: string, caret: number, back = false): number | undefined {
  const all = pairs(text);
  // A pair with nothing inside it but text is entered at its end, one with pairs inside it at its start.
  const stops = all.map(({ open, close }) => (all.some((other) => other.open > open && other.close < close) ? open + 1 : close));
  for (const gap of text.matchAll(/ \\,/g)) stops.push(gap.index);
  stops.sort((a, b) => a - b);
  if (!back) return stops.find((stop) => stop > caret);
  // "The one before" is before the pair the caret is in, not that pair's own start.
  const inside = all.filter(({ open, close }) => open < caret && caret <= close).at(-1);
  return stops.findLast((stop) => stop < (inside ? inside.open + 1 : caret));
}

/** The command and braces of the piece around the caret, as ranges to mark. */
export function around(text: string, caret: number): [number, number][] {
  const all = pairs(text);
  let first = all.filter(({ open, close }) => open < caret && caret <= close).at(-1);
  if (!first) return [];
  const chain = [first];
  const joins = (a: number, b: number) => /^[\^_]?$/.test(text.slice(a + 1, b));
  for (let before; (before = all.find((p) => p.close < first!.open && joins(p.close, first!.open))); ) chain.unshift((first = before));
  for (let after, last = chain.at(-1)!; (after = all.find((p) => p.open > last.close && joins(last.close, p.open))); ) chain.push((last = after));
  const head = /(\\[a-zA-Z]+[\^_]?|[\^_])$/.exec(text.slice(0, first.open))?.[0] ?? "";
  const marks: [number, number][] = [[first.open - head.length, first.open + 1]];
  for (let i = 1; i < chain.length; i++) marks.push([chain[i - 1].close, chain[i].open + 1]);
  marks.push([chain.at(-1)!.close, chain.at(-1)!.close + 1]);
  return marks;
}
