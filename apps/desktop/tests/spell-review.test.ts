// From the review of spell-check: whatever is done to the text, here or on a second device, a mark stands exactly on a wrong word.
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Node } from "@tiptap/pm/model";
import { TextSelection } from "@tiptap/pm/state";
import * as Y from "yjs";

const { createEditor } = await import("../src/lib/editor/editor.ts");
const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { Speller, spelling, wordsIn, misspeltAt } = await import("../src/lib/editor/spell.ts");
const { encode } = await import("./fixtures.ts");

const words = { words: (key: string) => key };
const RIGHT = new Set(["dobre", "slovo", "a", "b"]);
const wait = (ms: number) => new Promise((done) => setTimeout(done, ms));
function randomOf(seed: number) {
  let state = seed;
  return (below: number) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return Math.floor((state / 2 ** 32) * below);
  };
}

test("random edits, undo and a second device: no mark on the wrong word, none left behind, nothing written", async () => {
  for (let seed = 1; seed <= 25; seed++) {
    const random = randomOf(seed);
    const p = (text: string) => ({ type: "paragraph", content: [{ type: "text", text }] });
    const first = encode(schemaOf(blocks(words)), { type: "doc", content: ["dobre zle slovo", "chybaa dobre", "slovo zle zle"].map(p) } as never);
    const [mine, other] = [new Y.Doc(), new Y.Doc()];
    for (const doc of [mine, other]) Y.applyUpdate(doc, first);
    const speller = new Speller(["sk"], async (_, list) => ({ wrong: list.flatMap((word, at) => (RIGHT.has(word) ? [] : [at])), unchecked: [], states: ["checked"] }));
    const visible = ({ state }: { state: { doc: Node } }) => {
      const found: { node: Node; pos: number }[] = [];
      state.doc.descendants((node, pos) => void (node.isTextblock && found.push({ node, pos })));
      return found;
    };
    const mount = (doc: Y.Doc, extensions: never[]) => createEditor(doc, { ...words, page: "page" }, { element: document.body.appendChild(document.createElement("div")), extensions });
    const marks = spelling(speller, { visible, pause: 1 });
    const [here, there] = [mount(mine, [marks.extension as never]), mount(other, [])];
    const spots = () => {
      const found: string[] = [];
      here.state.doc.descendants((node, pos) => {
        if (!node.isTextblock) return;
        for (const { text, from, to } of wordsIn(node)) {
          const at = misspeltAt(here.state, pos + 1 + from);
          if (at && at.from === pos + 1 + from && at.to === pos + 1 + to) found.push(text);
        }
      });
      return found;
    };
    const check = (say: string) => {
      const shown = [...here.view.dom.querySelectorAll(".misspelt")].map((item) => item.textContent!);
      assert.deepEqual(shown, spots(), `seed ${seed}, ${say}: each mark is one whole word`);
      for (const word of shown) assert.ok(speller.isWrong(word), `seed ${seed}, ${say}: "${word}" was judged wrong`);
    };
    await wait(8);
    check("opened");
    for (let step = 0; step < 40; step++) {
      const size = here.state.doc.content.size;
      const at = TextSelection.near(here.state.doc.resolve(random(size + 1))).from;
      const kind = random(8);
      if (kind < 3) here.view.dispatch(here.state.tr.setSelection(TextSelection.create(here.state.doc, at)).insertText(["x", " ", "zle ", " a"][random(4)]));
      else if (kind === 3) here.chain().setTextSelection(at).splitBlock().run();
      else if (kind === 4) here.view.dispatch(here.state.tr.delete(...([at, Math.min(at + 1 + random(6), here.state.doc.resolve(at).end())] as [number, number])));
      else if (kind === 5) here.commands.undo();
      else if (kind === 6) here.commands.redo();
      else {
        Y.applyUpdate(other, Y.encodeStateAsUpdate(mine));
        const spot = TextSelection.near(there.state.doc.resolve(random(there.state.doc.content.size + 1))).from;
        there.view.dispatch(there.state.tr.insertText(["y", " zle "][random(2)], spot));
        Y.applyUpdate(mine, Y.encodeStateAsUpdate(other));
      }
      check(`step ${step}, kind ${kind}`);
      if (random(3) === 0) await wait(4);
    }
    here.commands.blur();
    marks.again();
    const before = Y.encodeStateVector(mine);
    await wait(25);
    check("at rest");
    const wrong: string[] = [];
    here.state.doc.descendants((node) => void (node.isTextblock && wrong.push(...wordsIn(node).map(({ text }) => text).filter((text) => !RIGHT.has(text)))));
    assert.deepEqual(spots(), wrong, `seed ${seed}: every wrong word has its mark`);
    assert.deepEqual(Y.encodeStateVector(mine), before, "drawing writes nothing");
    assert.ok(!here.getHTML().includes("misspelt") && !JSON.stringify(here.getJSON()).includes("spelling"));
    here.destroy();
    there.destroy();
  }
});
