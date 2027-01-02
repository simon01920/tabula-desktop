// SPDX-License-Identifier: AGPL-3.0-only
// Independent review 2027-01-02: no LaTeX may choose the style that `createField` sets by script.
import "./dom.ts";
import assert from "node:assert/strict";
import { registerHooks } from "node:module";
import { after, test } from "node:test";

registerHooks({ resolve: (name, context, next) => (name === "mathlive" ? { url: new URL("../node_modules/mathlive/mathlive.min.mjs", import.meta.url).href, shortCircuit: true } : next(name, context)) });
const page = window as unknown as Record<string, never> & { close(): void; ShadowRoot: typeof ShadowRoot; ElementInternals: { prototype: object } };
for (const key of ["customElements", "ShadowRoot", "ElementInternals", "CustomEvent", "UIEvent", "InputEvent", "DOMRect", "AbortController"]) Object.defineProperty(globalThis, key, { value: page[key], configurable: true, writable: true });
const Watcher = class { observe() {} unobserve() {} disconnect() {} };
Object.assign(globalThis, { ResizeObserver: Watcher });
Object.assign(window, { ResizeObserver: Watcher });
Object.defineProperty(document, "fonts", { value: Object.assign([], { ready: Promise.resolve() }) });
Reflect.deleteProperty(page.ElementInternals.prototype, "role");
const fragment = Object.getPrototypeOf(page.ShadowRoot.prototype) as ShadowRoot;
const find = fragment.querySelector;
fragment.querySelector = function (this: ShadowRoot, what: string) {
  return what === ":host > span" ? [...this.children].find((child) => child.tagName === "SPAN") ?? null : find.call(this, what);
} as typeof find;
after(() => page.close());

const { createField } = await import("../src/lib/editor/formula-visual.ts");

// What a paste leads to after VisualField's guard, which looks for `\htmlData` as it is written and finds none of these.
for (const latex of ["\\csname htmlData\\endcsname{style=position:fixed;top:0;left:0}{x}", "\\csname htmlData\\endcsname{Style=position:fixed;top:0;left:0}{x}", "^^5chtmlData{style=position:fixed;top:0;left:0}{x}"]) {
  test(`a formula cannot bring its own style: ${latex.slice(0, 32)}`, async () => {
    const field = await createField(document.body, "Formula");
    field.setValue(latex);
    await new Promise((done) => setTimeout(done, 100));
    const content = field.shadowRoot!.querySelector("[part=content]")!;
    assert(content.querySelector("span"), "the field has drawn something");
    assert.deepEqual([...content.querySelectorAll<HTMLElement>("*")].map((one) => one.style.position).filter((position) => position === "fixed"), []);
  });
}
