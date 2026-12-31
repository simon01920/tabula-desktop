// A browser's document for the editor's tests: import it before anything of Tiptap.
import { readFileSync } from "node:fs";
import { registerHooks, stripTypeScriptTypes } from "node:module";
import { compileModule } from "svelte/compiler";
import { JSDOM } from "jsdom";

const { window } = new JSDOM("<!doctype html><html><body></body></html>", { pretendToBeVisual: true });
for (const key of ["window", "document", "navigator", "Node", "Element", "HTMLElement", "MutationObserver", "DOMParser", "Event", "KeyboardEvent", "CompositionEvent", "getSelection", "getComputedStyle", "requestAnimationFrame", "cancelAnimationFrame", "innerWidth", "innerHeight"]) {
  const value = (window as unknown as Record<string, unknown>)[key];
  Object.defineProperty(globalThis, key, { value: typeof value === "function" && !/^[A-Z]/.test(key) ? value.bind(window) : value, configurable: true, writable: true });
}
// What ProseMirror measures; jsdom has no layout.
const box = { x: 0, y: 0, left: 0, right: 0, top: 0, bottom: 0, width: 0, height: 0, toJSON: () => ({}) } as DOMRect;
window.Range.prototype.getClientRects = () => [box] as unknown as DOMRectList;
window.Range.prototype.getBoundingClientRect = () => box;
window.Element.prototype.getClientRects = () => [box] as unknown as DOMRectList;
window.document.elementFromPoint = () => null;
Object.assign(globalThis, { ClipboardEvent: class extends window.Event {} });

// `.svelte.ts` files with runes, as Vite hands them out.
registerHooks({
  load(url, context, next) {
    if (!url.endsWith(".svelte.ts")) return next(url, context);
    const source = stripTypeScriptTypes(readFileSync(new URL(url), "utf8"), { mode: "transform" });
    return { format: "module", shortCircuit: true, source: compileModule(source, { filename: url, generate: "client" }).js.code };
  },
});
