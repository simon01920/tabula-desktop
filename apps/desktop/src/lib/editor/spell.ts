// Spell-check of the text that is seen (EDITOR §2.2): what is asked, when, and the marks. They are decorations: nothing is written into
// the note, and no key waits for an answer.
import { Extension } from "@tiptap/core";
import type { Node } from "@tiptap/pm/model";
import { Plugin, PluginKey, TextSelection, type EditorState } from "@tiptap/pm/state";
import { Decoration, DecorationSet, type EditorView } from "@tiptap/pm/view";
import { ySyncPluginKey } from "@tiptap/y-tiptap";
import type { SpellCheck } from "../bindings/SpellCheck";
import type { SpellState } from "../bindings/SpellState";
import { touched, type Change } from "./actions.ts";

/** Of one request (`MAX_WORDS` in Rust). */
export const MOST = 2_000;
/** Of words that got no answer the first time. */
const FEW = 200;
/**
 * Of quiet after writing, before anything is looked at. In a note of 10,000 blocks drawing the marks takes as long as a key does (about 55 ms),
 * and a key that comes just then waits for it: so not in the short breaks between two words.
 */
const PAUSE = 1_000;
/** After scrolling. */
const STILL = 400;
// shortcut: a paragraph longer than this is not checked; cutting it into words would take longer than a frame or two. Look only at its
// visible part if anybody writes one.
const LONGEST = 100_000;

export type Word = { text: string; from: number; to: number };
export type Ask = (languages: string[], words: string[]) => Promise<SpellCheck>;
type Block = { node: Node; pos: number };

/** The dictionaries of a note: none for "none", a second one only if it is another. `own`: for a note that names none (DATA_MODEL §3.1). */
export function languagesOf({ spellLanguage, spellLanguage2 }: { spellLanguage: string | null; spellLanguage2: string | null }, own: string): string[] {
  const first = spellLanguage ?? own;
  if (first === "none") return [];
  return spellLanguage2 && spellLanguage2 !== first ? [first, spellLanguage2] : [first];
}

const segmenter = new Intl.Segmenter(undefined, { granularity: "word" });
/**
 * Addresses, with their sign or without ("sme.sk/sport"), and words with a digit or "_". Found here, because a web view cuts them in
 * another way than Node does.
 */
const NO_WORDS = /\S*(?::\/\/|@)\S*|[\p{L}\p{N}-]+(?:\.[\p{L}\p{N}-]+)+(?:\/\S*)?|\p{L}*[\p{N}_][\p{L}\p{N}_]*/gu;
/** The words of a block by their place in it. Rust leaves out some more: too long, two scripts. */
function cut(node: Node): Word[] {
  if (node.type.spec.code || node.content.size > LONGEST) return [];
  // As long as the block itself, so that places agree: a formula or a chip is one place.
  let text = "";
  node.forEach((child) => {
    text += child.isText && !child.marks.some(({ type }) => type.name === "link" || type.name === "code") ? child.text : " ".repeat(child.nodeSize);
  });
  // Piece by piece, and no long piece at all: the search takes the square of the length.
  text = text.replace(/\S+/g, (piece) => (piece.length > 200 ? " ".repeat(piece.length) : piece.replace(NO_WORDS, (found) => " ".repeat(found.length))));
  const words: Word[] = [];
  for (const { segment, index, isWordLike } of segmenter.segment(text)) {
    if (isWordLike) words.push({ text: segment, from: index, to: index + segment.length });
  }
  return words;
}
/** A block that did not change is the same object, and is not read again. */
const read = new WeakMap<Node, Word[]>();
export function wordsIn(node: Node): Word[] {
  const words = read.get(node) ?? cut(node);
  read.set(node, words);
  return words;
}

/** What is known about the words of one note. */
export class Speller {
  languages: string[];
  /** One for each language, from the last answer. */
  states: SpellState[] = [];
  onstates?: () => void;
  #ask: Ask;
  /** "open": it got no answer once. */
  #known = new Map<string, "right" | "wrong" | "open">();
  #era = 0;

  constructor(languages: string[], ask: Ask) {
    this.languages = languages;
    this.#ask = ask;
  }
  isWrong = (word: string) => this.#known.get(word) === "wrong";
  /** What to ask next: new words first, then, in small lots, those without an answer. */
  next(words: Iterable<string>): string[] {
    if (!this.languages.length) return [];
    const all = [...new Set(words)];
    const fresh = all.filter((word) => !this.#known.has(word));
    return fresh.length ? fresh.slice(0, MOST) : all.filter((word) => this.#known.get(word) === "open").slice(0, FEW);
  }
  /** False: what was known has been forgotten meanwhile, so the answer counts for nothing. */
  async learn(words: string[]): Promise<boolean> {
    const era = this.#era;
    const { wrong, unchecked, states } = await this.#ask(this.languages, words);
    if (era !== this.#era) return false;
    this.states = states;
    this.onstates?.();
    // It may be there the next time. Nothing has been judged.
    if (states.includes("noWorker")) return false;
    const [isWrong, isOpen] = [new Set(wrong), new Set(unchecked)];
    // Without an answer twice: it stays unmarked and is not asked again.
    words.forEach((word, at) => this.#known.set(word, isWrong.has(at) ? "wrong" : isOpen.has(at) && !this.#known.has(word) ? "open" : "right"));
    return true;
  }
  /** The note has other languages now. Ask again after it. */
  speak(languages: string[]) {
    [this.languages, this.states] = [languages, []];
    this.onstates?.();
  }
  /** After a change of the languages, the dictionaries, the own words or the switch. The marks stay until the new answer. */
  forget() {
    this.#era++;
    this.#known.clear();
  }
}

/** The blocks of text in the window. What is folded away or scrolled out has no place there. */
function inWindow(view: EditorView): Block[] {
  const all = view.dom.children;
  const box = (view.dom.closest(".scroll") ?? document.documentElement).getBoundingClientRect();
  const [top, bottom] = [Math.max(0, box.top), Math.min(innerHeight, box.bottom)];
  let [low, high] = [0, all.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    if (all[middle].getBoundingClientRect().bottom < top) low = middle + 1;
    else high = middle;
  }
  const found: Block[] = [];
  const look = (element: Element) => {
    const { top: from, bottom: to, height } = element.getBoundingClientRect();
    if (!height || to < top || from > bottom) return;
    const at = view.state.doc.resolve(view.posAtDOM(element, 0));
    // What a school block shows is its record's, not the note's.
    const isOwn = Array.from({ length: at.depth }, (_, depth) => at.node(depth)).some(({ type }) => type.spec.atom);
    if (at.depth && at.parent.isTextblock && !isOwn) found.push({ node: at.parent, pos: at.before() });
  };
  const texts = "p, h1, h2, h3, summary";
  for (; low < all.length && all[low].getBoundingClientRect().top <= bottom; low++) {
    if (all[low].matches(texts)) look(all[low]);
    else all[low].querySelectorAll(texts).forEach(look);
  }
  return found;
}

const key = new PluginKey<DecorationSet>("spelling");
/** `aria-invalid="spelling"` makes the web view set the same marker for screen readers as its own checker would (EDITOR §2.2). */
const mark = (from: number, to: number) => Decoration.inline(from, to, { class: "misspelt", "aria-invalid": "spelling" });
const same = (a: Decoration[], b: Decoration[]) => a.length === b.length && a.every(({ from, to }, at) => from === b[at].from && to === b[at].to);

/** `onkey`: F7, for the word at the caret. `visible` and `pause`: other ones in the tests. */
export const spelling = (speller: Speller, { onkey, visible = inWindow, pause = PAUSE }: { onkey?: () => void; visible?: (view: EditorView) => Block[]; pause?: number } = {}) => {
  let again = () => {};
  /** Undo and other devices replace the text, and its marks with it. Most answers are known, so they come back at once. */
  let isReplaced = false;
  /** The student is at a word: not after opening the note or Undo, where the caret stands at words that nobody is writing. */
  let isWriting = false;
  const extension = Extension.create({
    name: "spelling",
    // Always taken: the web view would ask about browsing with a caret.
    addKeyboardShortcuts: () => ({ F7: () => (onkey?.(), true) }),
    addProseMirrorPlugins: () => [
      new Plugin<DecorationSet>({
        key,
        state: {
          init: () => DecorationSet.empty,
          apply(tr, before) {
            if (tr.docChanged) {
              const outside = tr.getMeta(ySyncPluginKey) as { isUndoRedoOperation?: boolean } | undefined;
              isReplaced ||= !!outside;
              if (!outside || outside.isUndoRedoOperation) isWriting = !outside;
            }
            const next = tr.getMeta(key) as DecorationSet | undefined;
            if (next) return next;
            if (!tr.docChanged || before === DecorationSet.empty) return before;
            const set = before.map(tr.mapping, tr.doc);
            // A word that is being changed is not judged until it is left.
            const { from, to } = touched([tr]);
            return to < 0 ? set : set.remove(set.find(from, to));
          },
        },
        props: { decorations: (state) => key.getState(state) },
        view(view) {
          let timer: ReturnType<typeof setTimeout> | undefined;
          let isAsking = false;
          const later = (ms = pause) => {
            clearTimeout(timer);
            timer = setTimeout(look, ms);
          };
          function draw(blocks: Block[]) {
            const { doc, selection } = view.state;
            const before = key.getState(view.state)!;
            const caret = isWriting && selection.empty && view.hasFocus() ? selection.from : -1;
            const marks = blocks.flatMap(({ node, pos }) =>
              wordsIn(node)
                .filter(({ text }) => speller.isWrong(text))
                .map(({ from, to }) => ({ from: pos + 1 + from, to: pos + 1 + to }))
                // The word at the caret is still being written, unless it has its mark already.
                .filter(({ from, to }) => caret < from || caret > to || before.find(from, to).length)
                .map(({ from, to }) => mark(from, to)),
            );
            if (!same(before.find(), marks)) view.dispatch(view.state.tr.setMeta(key, DecorationSet.create(doc, marks)).setMeta("addToHistory", false));
          }
          async function look() {
            timer = undefined;
            if (view.isDestroyed) return;
            // One question at a time, and nothing is drawn into a word that is being composed.
            if (isAsking || view.composing) return later();
            const words = speller.next(visible(view).flatMap(({ node }) => wordsIn(node).map(({ text }) => text)));
            let isNew = false;
            if (words.length) {
              isAsking = true;
              isNew = await speller.learn(words).catch(() => false);
              isAsking = false;
              if (view.isDestroyed) return;
              // Written or scrolled meanwhile: the next look is on its way, and the answer is kept for it.
              if (timer !== undefined) return;
              if (view.composing) return later();
            }
            // From the text as it is now: an answer about words that are gone meanwhile marks nothing.
            if (isNew || !words.length) draw(visible(view));
            if (isNew) later(0);
          }
          again = () => (speller.forget(), later(0));
          const scrolled = () => later(Math.min(pause, STILL));
          const moved = () => later();
          // Whatever scrolls, also a table sideways; a toggle that opens or a picture that loads changes the height.
          document.addEventListener("scroll", scrolled, true);
          const size = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(moved);
          size?.observe(view.dom);
          view.dom.addEventListener("blur", moved);
          later(0);
          return {
            update(_, before) {
              if (view.state.doc !== before.doc || !view.state.selection.eq(before.selection)) later(isReplaced ? 0 : pause);
              isReplaced = false;
            },
            destroy() {
              clearTimeout(timer);
              document.removeEventListener("scroll", scrolled, true);
              size?.disconnect();
              view.dom.removeEventListener("blur", moved);
            },
          };
        },
      }),
    ],
  });
  return { extension, /** Everything that is seen is asked anew. */ again: () => again() };
};

/** The marked word at a place. */
export function misspeltAt(state: EditorState, pos: number): Word | undefined {
  const found = key.getState(state)?.find(pos, pos)[0];
  return found && { text: state.doc.textBetween(found.from, found.to), from: found.from, to: found.to };
}
/** In place of a word, with its formatting. Nothing happens if the word is not there any more. */
export const correct = ({ text, from, to }: Word, better: string): Change => ({ doc }, tr) => {
  if (to > doc.content.size || doc.textBetween(from, to) !== text) return false;
  tr.insertText(better, from, to);
  return !!tr.setSelection(TextSelection.create(tr.doc, from + better.length));
};
