// Run: node --test apps/desktop/tests/*.test.ts
import assert from "node:assert/strict";
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { test } from "node:test";
import { runInNewContext } from "node:vm";
import { JSDOM } from "jsdom";
import { compile } from "svelte/compiler";
import { drawings, loops, pictures, states } from "../src/lib/ui/characters.ts";

const file = (path: string) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

test("every picture has its stated size and stays small, and every state has its picture", () => {
  for (const [name, size] of Object.entries(pictures)) {
    const path = new URL(`../static/characters/${name}.webp`, import.meta.url);
    const webp = readFileSync(path);
    assert.equal(webp.toString("latin1", 12, 16), "VP8X", `${name}: WebP with alpha`);
    assert.deepEqual([webp.readUIntLE(24, 3) + 1, webp.readUIntLE(27, 3) + 1], [...size], name);
    assert.ok(Math.max(...size) <= 480 && statSync(path).size < 41_000, name);
  }
  const all = Object.keys(pictures);
  for (const [name, loop] of Object.entries(loops)) {
    const size = pictures[name as keyof typeof pictures];
    let bytes = statSync(new URL(`../static/characters/${name}.webp`, import.meta.url)).size;
    for (let n = 2; n <= drawings[loop]; n++) {
      const webp = readFileSync(new URL(`../static/characters/${name}-${n}.webp`, import.meta.url));
      assert.deepEqual([webp.readUIntLE(24, 3) + 1, webp.readUIntLE(27, 3) + 1], [...size], `${name}-${n}`);
      bytes += webp.length;
      assert.ok(!webp.equals(readFileSync(new URL(`../static/characters/${name}.webp`, import.meta.url))), `${name}-${n} is a copy`);
      all.push(`${name}-${n}`);
    }
    assert.ok(bytes < 150_000, `${name}: ${bytes} bytes`);
  }
  assert.deepEqual(readdirSync(new URL("../static/characters/", import.meta.url)).sort(), all.map((name) => `${name}.webp`).sort());
  for (const [state, { character, pose }] of Object.entries(states)) assert.ok(`${character}-${pose}` in pictures, state);
  for (const [, name, width, height] of file("src/app.html").matchAll(/characters\/([a-z]+-[a-z]+)(?:-\d)?\.webp" alt="" width="(\d+)" height="(\d+)"/g)) {
    assert.ok(existsSync(new URL(`../static/characters/${name}.webp`, import.meta.url)), name);
    const own = pictures[name as keyof typeof pictures];
    assert.ok(Math.abs(own[0] / own[1] - Number(width) / Number(height)) < 0.02, `${name} in app.html`);
  }
});

test("the fox wherever it has a drawing, and the greeting is a still fox", () => {
  const who = (state: keyof typeof states) => `${states[state].character}-${states[state].pose}`;
  assert.deepEqual(
    (["tasksNotFound", "todayNoLessons", "absencesNone", "noteEmpty", "subjectNoPages", "pageMissing", "greetingDay", "greetingEvening"] as const).map(who),
    ["fox-search", "fox-yawn", "fox-hello", "fox-writing", "fox-hello", "fox-search", "fox-hello", "fox-yawn"],
  );
  assert.match(file("src/lib/views/Today.svelte"), /<Character \{\.\.\.greeting\} size=\{64\} still \/>/);
  assert.match(file("src/lib/views/Today.svelte"), /data\?\.isEvening \? states\.greetingEvening/);
  assert.match(file("src/lib/ui/Character.svelte"), /files = \$derived\(still \? \[name\] : filesOf\(name\)\)/);
});

test("a character moves with Default and Faster; with None and the system's wish only its first drawing shows", () => {
  const css = file("static/launch.css");
  const component = compile(file("src/lib/ui/Character.svelte"), { filename: "Character.svelte", css: "external" }).css!.code;
  assert.doesNotMatch(component, /!important|@media/);
  // At rest the further drawings are not seen; only an animation, which the one rule stops, shows them.
  assert.match(css, /\.loop > img \+ img \{ opacity: 0; \}/);
  for (const kind of Object.keys(drawings)) assert.match(css, new RegExp(`\\.loop-${kind} > img:nth-child\\(2\\) \\{ animation: [\\w-]+ [1-9][\\d.]*s step-end infinite; \\}`), kind);
  const rule = /^(\[data-motion="none"\][^{]*)\{ animation: none !important;/m.exec(css)![1];
  // jsdom knows no pseudo-elements; an image is an element.
  const stop = rule.split(",").filter((part) => !part.includes("::")).join();
  for (const [stored, wish, still] of [[null, false, false], ["faster", false, false], ["none", false, true], [null, true, true], ["faster", true, true]] as const) {
    const { window } = new JSDOM(`<span class="loop"><img></span>`);
    runInNewContext(file("static/launch.js"), { document: window.document, window: { __TAURI_INTERNALS__: {} }, localStorage: { getItem: (key: string) => (key === "shell.motion" ? stored : null) }, navigator: { languages: ["en"] }, matchMedia: () => ({ matches: wish }), Intl, addEventListener() {} });
    assert.equal(window.document.querySelector("img")!.matches(stop), still, `${stored}, system asks: ${wish}`);
  }
});
