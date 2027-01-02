// Text on every surface, from the token file alone, on the worst colour the backdrop can have (docs/DESIGN_SYSTEM.md §9.1).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

type Colour = [number, number, number, number];
const note = readFileSync(new URL("../src/lib/editor/editor.css", import.meta.url), "utf8");
const css = readFileSync(new URL("../src/styles/tokens.css", import.meta.url), "utf8");
const block = (selector: string) => Object.fromEntries([...(css.split(`\n${selector} {`)[1]?.split("}")[0] ?? "").matchAll(/--([\w-]+): ([^;]+);/g)].map(([, name, value]) => [name, value]));
const parse = (text: string): Colour => {
  if (text.startsWith("rgba")) return text.slice(5, -1).split(",").map(Number) as Colour;
  const hex = text.length === 4 ? text.replace(/[\da-f]/gi, "$&$&") : text;
  return [1, 3, 5].map((at) => parseInt(hex.slice(at, at + 2), 16)).concat(1) as Colour;
};
const over = ([r, g, b, a]: Colour, below: Colour) => [r, g, b].map((c, i) => c * a + below[i] * (1 - a)).concat(1) as Colour;
/** The filter of --blur: saturate(1.5). */
const saturate = (c: Colour) => {
  const grey = 0.213 * c[0] + 0.715 * c[1] + 0.072 * c[2];
  return c.map((v, i) => (i === 3 ? 1 : Math.min(255, Math.max(0, grey + 1.5 * (v - grey))))) as Colour;
};
const light = (c: Colour) => c.slice(0, 3).reduce((sum, v, i) => sum + [0.2126, 0.7152, 0.0722][i] * ((v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4), 0);
const contrast = (a: Colour, b: Colour) => (Math.max(light(a), light(b)) + 0.05) / (Math.min(light(a), light(b)) + 0.05);

const base = block(":root");
const dark = { ...base, ...block(':root[data-theme="dark"]') };
const variants = {
  light: base,
  dark,
  "solid light": { ...base, ...block(":root.solid") },
  "solid dark": { ...dark, ...block(':root.solid[data-theme="dark"]') },
};

for (const [name, tokens] of Object.entries(variants)) {
  test(`contrast: ${name}`, () => {
    const c = (token: string) => parse(tokens[token]);
    const solid = name.startsWith("solid");
    const filter = solid ? (colour: Colour) => colour : saturate;
    const stops = tokens.wall.match(/#[\da-f]{6}/g)!.map(parse);
    const wall = solid ? stops : stops.flatMap((stop) => [stop, over(c("sheet"), stop)]);
    const windows = wall.map((colour) => over(c("pane"), filter(colour)));
    const surfaces: Record<string, Colour[]> = {
      window: windows,
      inspector: windows.map((colour) => over(c("side"), filter(colour))),
      // An overlay lies over any content: black, white and the window itself.
      overlay: [[0, 0, 0, 1], [255, 255, 255, 1], ...windows].map((colour) => over(c("float"), filter(colour as Colour))),
      paper: windows.map((colour) => over(c("paper"), colour)),
      card: [c("card")],
      nested: [c("nested")],
      search: windows.map((colour) => over(c("pill"), colour)),
    };
    const worst: Record<string, number> = {};
    const measure = (label: string, front: Colour, backs: Colour[], least: number) => {
      worst[label] = Math.round(Math.min(...backs.map((back) => contrast(front, back))) * 100) / 100;
      assert.ok(worst[label] >= least, `${label}: ${worst[label]}`);
    };
    for (const [surface, backs] of Object.entries(surfaces)) {
      for (const token of ["text", "pencil"]) measure(`${token} on ${surface}`, c(token), backs, 4.5);
      if (surface === "nested" || surface === "search") continue;
      for (const token of ["ink", "red", "changed"]) measure(`${token} on ${surface}`, c(token), backs, 4.5);
      const picked = backs.map((back) => over(c("sel"), back));
      measure(`text on a selected row, ${surface}`, c("text"), picked, 4.5);
      measure(`edge on ${surface}`, c("edge"), backs, 3);
    }
    // The line under a misspelt word, on everything that a note can have under its text: each paper, a callout, and a highlight or a cell in
    // each colour of the palette (editor.css, table.css).
    const colours = [...note.matchAll(/--c: (#\w+)/g)].map(([, value]) => parse(value));
    const papers = [...surfaces.paper, c("card"), c("cream"), c("nested")];
    assert.ok(colours.length === 7);
    measure("misspelt", c("red"), [...papers, ...papers.flatMap((paper) => colours.map(([r, g, b]) => over([r, g, b, 0.3], paper)))], 3);
    measure("button", c("on-btn"), [c("btn")], 4.5);
    measure("NOW", [0, 0, 0, 1], [c("hl")], 4.5);
    if (process.env.SHOW) console.log(name, worst);
  });
}
