// Colours of code blocks. Only a code block that was touched is read again: walking the whole note at every key is what made long notes slow.
import type { Node } from "@tiptap/pm/model";
import { Plugin, PluginKey, type Transaction } from "@tiptap/pm/state";
import { Decoration, DecorationSet } from "@tiptap/pm/view";
import bash from "highlight.js/lib/languages/bash";
import c from "highlight.js/lib/languages/c";
import cpp from "highlight.js/lib/languages/cpp";
import csharp from "highlight.js/lib/languages/csharp";
import css from "highlight.js/lib/languages/css";
import java from "highlight.js/lib/languages/java";
import javascript from "highlight.js/lib/languages/javascript";
import json from "highlight.js/lib/languages/json";
import python from "highlight.js/lib/languages/python";
import sql from "highlight.js/lib/languages/sql";
import typescript from "highlight.js/lib/languages/typescript";
import xml from "highlight.js/lib/languages/xml";
import { createLowlight } from "lowlight";
import { touched } from "./actions.ts";

const lowlight = createLowlight({ bash, c, cpp, csharp, css, java, javascript, json, python, sql, typescript, xml });
/** Longer ones stay plain: colouring them would be felt at every key. */
const LONGEST = 20_000;
type Tree = { children?: Tree[]; value?: string; properties?: { className?: unknown } };

function of(node: Node, pos: number): Decoration[] {
  const { language } = node.attrs;
  const text = node.textContent;
  if (!language || text.length > LONGEST || !lowlight.registered(language)) return [];
  const all: Decoration[] = [];
  let at = pos + 1;
  const walk = (tree: Tree, names: string) => {
    if (tree.value !== undefined) {
      if (names) all.push(Decoration.inline(at, at + tree.value.length, { class: names }));
      at += tree.value.length;
      return;
    }
    const own = Array.isArray(tree.properties?.className) ? tree.properties.className.join(" ") : "";
    for (const child of tree.children ?? []) walk(child, own || names);
  };
  walk(lowlight.highlight(language, text) as Tree, "");
  return all;
}
const isCode = (node: Node) => node.type.name === "codeBlock";
function changed(tr: Transaction, before: DecorationSet): DecorationSet {
  const { from, to } = touched([tr]);
  const set = before.map(tr.mapping, tr.doc);
  if (to < 0) return set;
  let next = set;
  tr.doc.nodesBetween(Math.max(0, from), Math.min(tr.doc.content.size, to), (node, pos) => {
    if (!isCode(node)) return !node.isTextblock;
    next = next.remove(next.find(pos, pos + node.nodeSize)).add(tr.doc, of(node, pos));
    return false;
  });
  return next;
}
export function colours() {
  const key = new PluginKey<DecorationSet>("codeColours");
  const all = (doc: Node) => {
    const found: Decoration[] = [];
    doc.descendants((node, pos) => {
      if (isCode(node)) found.push(...of(node, pos));
      return !node.isTextblock;
    });
    return DecorationSet.create(doc, found);
  };
  return new Plugin<DecorationSet>({
    key,
    state: { init: (_, { doc }) => all(doc), apply: (tr, before) => (tr.docChanged ? changed(tr, before) : before) },
    props: { decorations: (state) => key.getState(state) },
  });
}
