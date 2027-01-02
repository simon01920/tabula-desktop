// The blocks and marks of a note, as docs/specs/EDITOR_SCHEMA.md lists them. A test compares the two; nothing else decides names.
import { Extension, getExtensionField, getSchema, InputRule, Mark, Node, type AnyExtension, type NodeViewRenderer } from "@tiptap/core";
import Code from "@tiptap/extension-code";
import { Details, DetailsContent, DetailsSummary } from "@tiptap/extension-details";
import Highlight from "@tiptap/extension-highlight";
import { TaskItem, TaskList } from "@tiptap/extension-list";
import { BlockMath, InlineMath } from "@tiptap/extension-mathematics";
import Subscript from "@tiptap/extension-subscript";
import Superscript from "@tiptap/extension-superscript";
import { TableCell, TableHeader, TableRow } from "@tiptap/extension-table";
import TextAlign from "@tiptap/extension-text-align";
import type { Node as Block, NodeSpec, ResolvedPos, Schema } from "@tiptap/pm/model";
import StarterKit from "@tiptap/starter-kit";
import katex, { type KatexOptions } from "katex";
import { embedOf } from "./embed.ts";
import { safeLink } from "./paste.ts";
import type { Stored } from "./store.ts";
import { NoteTable } from "./table/extension.ts";

/** EDITOR §8 H14: a longer text attribute is refused by the check in Rust, and everything after it would wait behind it. */
export const LONGEST = 4_096;
export const PALETTE = ["red", "orange", "yellow", "green", "blue", "purple", "gray"] as const;
export const CALLOUTS = ["note", "definition", "formula", "exam-tip", "warning"] as const;
/** What is stored, and how it is called. */
export const LANGUAGES = [["bash", "Bash"], ["c", "C"], ["cpp", "C++"], ["csharp", "C#"], ["css", "CSS"], ["java", "Java"], ["javascript", "JavaScript"], ["json", "JSON"], ["python", "Python"], ["sql", "SQL"], ["typescript", "TypeScript"], ["xml", "HTML, XML"]] as const;
/** An error is caught wherever this is used, and the source shown: KaTeX's own error text has an inline style, which the CSP refuses. */
export const mathOptions: KatexOptions = { throwOnError: true, trust: false, maxExpand: 1_000, maxSize: 50 };

/**
 * KaTeX gives the drawing of `\vec`, `\oiint` and a tall brace its width by a `style` attribute, which the CSP refuses too. Here
 * it is set by script, as KaTeX does everywhere else (KI-49). Not public, so held to the pinned version by a test.
 */
type Svg = { attributes: Record<string, string>; children: unknown[]; toNode(): SVGElement };
const drawing = (katex as unknown as { __domTree: { SvgNode: { prototype: Svg } } }).__domTree.SvgNode.prototype;
const { toNode } = drawing;
drawing.toNode = function () {
  const { style = "", ...attributes } = this.attributes;
  const node = toNode.call({ attributes, children: this.children } as Svg);
  node.style.cssText = style;
  return node;
};

/** In the schema from the first build, so that a later one can use them without making notes read-only here (EDITOR_SCHEMA §5). */
export const RESERVED = ["examLink", "flashcardBlock", "quizBlock", "mindMapBlock", "aiPageBlock", "audioBlock", "recordingBlock", "documentBlock", "inkBlock"] as const;
/** Stand in a line of text. */
export const CHIPS = ["lessonChip", "pageChip"] as const;

export type Options = {
  /** `t` of the interface. */
  words: (key: string, ...args: (string | number)[]) => string;
  /** How the blocks that only hold an ID are drawn. Without it: their name. */
  views?: Partial<Record<string, NodeViewRenderer>>;
  /** A formula was clicked, or made empty by `$$` and a space. */
  onformula?: (node: Block, pos: number) => void;
  /** The title of a linked page, for what leaves the note as words. */
  pageTitle?: (id: string) => string | undefined;
};

/** A block that holds an ID; its text is read from the record. Only its name goes to other apps, and nothing pasted can make one. */
const card = (name: string, attributes: string[], { words, views }: Options, more: Partial<NodeSpec> = {}) =>
  Node.create({
    name,
    group: more.group ?? "block",
    content: more.content,
    atom: true,
    draggable: true,
    inline: more.inline,
    addAttributes: () => Object.fromEntries(attributes.map((key) => [key, { default: null, rendered: false }])),
    renderHTML: () => [more.inline ? "span" : "p", words(`editor.block.${name}`)],
    addNodeView: () => views?.[name] ?? null,
  });
/** A part of a cue row (blocks/cue). */
const part = (name: "cuePrompt" | "cueNotes", content: string) => Node.create({ name, content, isolating: true, renderHTML: () => ["div", { class: name === "cuePrompt" ? "cue-prompt" : "cue-notes" }, 0] });

/** The parts of the starter kit, changed where ours differ. */
function kitWith(kit: AnyExtension, changes: Record<string, object>): AnyExtension[] {
  const parts = getExtensionField<() => AnyExtension[]>(kit, "addExtensions", { name: kit.name, options: kit.options, storage: {} })();
  return parts.map((item) => (changes[item.name] ? (item.extend(changes[item.name] as never) as AnyExtension) : item));
}
/** The first line of a list item stays a paragraph, though the schema accepts any block there. */
export const startsItem = ($pos: ResolvedPos) => $pos.depth > 1 && /^(list|task)Item$/.test($pos.node(-1).type.name) && $pos.index(-1) === 0;
/** Markdown shortcuts that make a block: not there, and not out of a heading. */
const guarded = {
  addInputRules(this: { parent?: () => InputRule[] }) {
    return (this.parent?.() ?? []).map(
      (rule) =>
        new InputRule({
          find: rule.find,
          undoable: rule.undoable,
          handler: (props) => {
            const $from = props.state.doc.resolve(props.range.from);
            const [, given = ""] = props.match;
            if (Number(given) > 999_999 || given.length > 40) return null; // the limits of EDITOR_SCHEMA §1 and §2
            return startsItem($from) || $from.parent.type.name !== "paragraph" ? null : rule.handler(props);
          },
        }),
    );
  },
};
const cell = (group: string) => ({ group: `block cell${group}` });
/** Combinations with Ctrl+Alt are AltGr on Central European keyboards (SHORTCUTS §1). Ours are in keys.ts. */
const noKeys = { addKeyboardShortcuts: () => ({}) };

const Callout = Node.create({
  name: "callout",
  group: "block",
  content: "block+",
  defining: true,
  addAttributes: () => ({ kind: { default: "note", rendered: false } }),
  renderHTML: () => ["div", 0],
});

/** A colour of the palette by name, never a value: it follows the theme. */
const colour = { color: { default: null, parseHTML: () => null, renderHTML: ({ color }: { color?: string }) => (color ? { "data-color": color } : {}) } };
const TextStyle = Mark.create({ name: "textStyle", addAttributes: () => colour, renderHTML: ({ HTMLAttributes }) => ["span", HTMLAttributes, 0] });

const NOT_BLOCKS = ["doc", "text", "hardBreak", "inlineMath", ...CHIPS] as string[];
/** The four attributes that every block has. None of them reaches the clipboard. */
const BlockAttributes = Extension.create({
  name: "blockAttributes",
  addGlobalAttributes() {
    const types = this.extensions.filter((item) => item.type === "node" && !NOT_BLOCKS.includes(item.name)).map((item) => item.name);
    const quiet = { default: null, rendered: false };
    return [
      { types, attributes: { blockId: quiet, aiMade: quiet, sourceBlockIds: quiet, sourceSegments: quiet } },
      { types: ["tableCell", "tableHeader"], attributes: { background: { ...quiet, rendered: true, renderHTML: ({ background }) => (background ? { "data-color": background } : {}) }, column: quiet } },
    ];
  },
});

export function blocks(options: Options): AnyExtension[] {
  const { words, views, onformula } = options;
  const math = { katexOptions: mathOptions, onClick: onformula };
  return [
    ...kitWith(
      StarterKit.configure({
        undoRedo: false,
        trailingNode: false, // it would write into every note that ends with another block (EDITOR §8 H12)
        code: false,
        heading: { levels: [1, 2, 3] },
        dropcursor: { color: false, width: 2, class: "drop-line" },
        link: { openOnClick: false, defaultProtocol: "https", isAllowedUri: (url) => !!safeLink(/^[a-z][\w+.-]*:/i.test(url) ? url : `https://${url}`) },
      }),
      {
        doc: { content: "(block | topBlock)+" },
        paragraph: { ...cell(""), ...noKeys },
        heading: { ...noKeys, ...guarded },
        blockquote: guarded,
        horizontalRule: guarded,
        bulletList: { ...cell(" list"), ...guarded },
        orderedList: { ...cell(" list"), ...guarded },
        // Tiptap wants a paragraph first; two devices could then lose a nested list that nobody touched (EDITOR_SCHEMA §2.1).
        listItem: { content: "block+" },
        codeBlock: {
          ...cell(""),
          ...guarded,
          renderHTML: ({ node }: { node: Block }) => ["pre", { "data-language": LANGUAGES.find(([name]) => name === node.attrs.language)?.[1] ?? null }, ["code", 0]],
          addKeyboardShortcuts(this: { parent?: () => Record<string, unknown> }) {
            return Object.fromEntries(Object.entries(this.parent?.() ?? {}).filter(([key]) => key !== "Mod-Alt-c"));
          },
        },
      },
    ),
    Code.extend({ excludes: "" }), // H10
    TaskList.extend(cell(" list")),
    TaskItem.extend({ content: "block+", ...guarded }).configure({ nested: true, a11y: { checkboxLabel: (node) => node.firstChild?.textContent || words("editor.block.taskItem") } }),
    Details.configure({ renderToggleButton: ({ element, isOpen }) => { element.setAttribute("aria-label", words(isOpen ? "editor.toggle.close" : "editor.toggle.open")); element.setAttribute("aria-expanded", String(isOpen)); } }),
    DetailsSummary.extend({ content: "inline*" }),
    DetailsContent.extend({ content: "block*" }),
    NoteTable,
    TableRow,
    TableHeader.extend({ content: "cell*" }),
    TableCell.extend({ content: "cell*" }),
    Callout.extend({ addNodeView: () => views?.callout ?? null }),
    InlineMath.extend({ addInputRules: () => [], renderHTML: ({ node }) => ["span", `$${node.attrs.latex}$`] }).configure(math),
    BlockMath.extend({ group: "block cell", draggable: true, addInputRules: () => [], renderHTML: ({ node }) => ["p", `$$${node.attrs.latex}$$`] }).configure({ ...math, katexOptions: { ...mathOptions, displayMode: true } }),
    card("image", ["attachmentId", "alt", "caption", "width"], options, { group: "block cell" }),
    card("fileAttachment", ["attachmentId", "width"], options),
    // No parse rule: only an address and the student's own choice make one, never pasted HTML (H6). Other programs get a link.
    card("embedBlock", ["url", "view", "height", "title"], options).extend({
      renderHTML({ node }) {
        const embed = embedOf(node.attrs);
        return embed ? ["p", ["a", { href: embed.href }, embed.title]] : ["p", String(node.attrs.url ?? "")];
      },
      renderText: ({ node }) => String(node.attrs.url ?? ""),
    }),
    card("homeworkBlock", ["taskId"], options, { content: "cell*" }),
    card("pageBreak", [], options, { group: "topBlock" }),
    Node.create({ name: "cueBlock", group: "topBlock", content: "cuePrompt cueNotes", allowGapCursor: false, renderHTML: () => ["div", 0], addNodeView: () => views?.cueBlock ?? null }),
    part("cuePrompt", "inline*"),
    part("cueNotes", "block*"),
    card("lessonChip", ["lessonId"], options, { group: "inline", inline: true }),
    card("pageChip", ["pageId", "targetBlockId", "targetPart", "targetArea"], options, { group: "inline", inline: true }).extend({
      // Other programs get the title; inside the app the chip itself is kept (keys.ts).
      renderHTML: ({ node }) => ["span", options.pageTitle?.(node.attrs.pageId) ?? words("editor.block.pageChip")],
      renderText: ({ node }) => options.pageTitle?.(node.attrs.pageId) ?? words("editor.block.pageChip"),
    }),
    card("examLink", ["examId"], options),
    card("flashcardBlock", ["cardId"], options),
    card("quizBlock", ["quizId"], options),
    card("mindMapBlock", [], options, { content: "bulletList*" }),
    card("aiPageBlock", ["attachmentId"], options),
    card("audioBlock", ["attachmentId"], options),
    card("recordingBlock", ["transcriptId"], options),
    card("documentBlock", ["pageId", "targetPart", "targetArea"], options),
    card("inkBlock", ["inkId"], options),
    Highlight.extend({ addAttributes: () => colour }),
    TextStyle,
    Superscript.extend(noKeys),
    Subscript.extend(noKeys),
    TextAlign.configure({ types: ["paragraph", "heading", "image"], alignments: ["left", "center", "right"] }),
    BlockAttributes,
  ];
}

/** Inline code is stored with a hash behind its name, because it allows other marks beside it. */
export const nameOf = (mark: string) => mark.replace(/--[\w+/=]{8}$/, "");

/** What a note contains that this build cannot keep unchanged; opening an editor on it would delete that for everybody (H1). */
export function foreign(content: Stored[], schema: Pick<Schema, "nodes" | "marks">): string | undefined {
  for (const node of content) {
    if (!("type" in node)) {
      if (node.text === null) return "embed";
      for (const [name, attrs] of Object.entries(node.marks)) {
        const mark = schema.marks[nameOf(name)];
        if (!mark) return name;
        const strange = Object.keys(attrs && typeof attrs === "object" ? attrs : {}).find((key) => !(key in (mark.spec.attrs ?? {})));
        if (strange) return `${name}.${strange}`;
      }
      continue;
    }
    const type = schema.nodes[node.type];
    if (!type) return node.type;
    const strange = Object.keys(node.attrs).find((key) => !(key in (type.spec.attrs ?? {})));
    if (strange) return `${node.type}.${strange}`;
    const inside = foreign(node.content, schema);
    if (inside) return inside;
  }
}

export const schemaOf = (extensions: AnyExtension[]) => getSchema(extensions);
