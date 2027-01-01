// Invented notes: one with every block of docs/specs/EDITOR_SCHEMA.md §2 for the tests, and one page to look at.
import type { Schema } from "@tiptap/pm/model";
import { prosemirrorJSONToYDoc } from "@tiptap/y-tiptap";
import * as Y from "yjs";
import { FIELD } from "../src/lib/editor/session.ts";

type Json = { type: string; attrs?: Record<string, unknown>; marks?: { type: string; attrs?: Record<string, unknown> }[]; text?: string; content?: Json[] };
export const id = (number: number) => `0000000${number % 10}-0000-4000-8000-${String(number).padStart(12, "0")}`;
const node = (type: string, attrs: Record<string, unknown> = {}, ...content: Json[]): Json => ({ type, attrs, ...(content.length ? { content } : {}) });
const text = (value: string, ...marks: (string | [string, Record<string, unknown>])[]): Json => ({ type: "text", text: value, ...(marks.length ? { marks: marks.map((mark) => (typeof mark === "string" ? { type: mark } : { type: mark[0], attrs: mark[1] })) } : {}) });
const p = (...content: (string | Json)[]) => node("paragraph", {}, ...content.map((item) => (typeof item === "string" ? text(item) : item)));

const href = { href: "https://example.org/tides", target: "_blank", rel: "noopener noreferrer nofollow", title: "Tides" };
/** Every row at least once, every attribute set once and absent once, one unknown value of each open list. */
export const everyBlock = (): Json => {
  let count = 100;
  const withIds = (item: Json): Json => {
    const isBlock = !["doc", "text", "hardBreak", "inlineMath", "lessonChip", "pageChip"].includes(item.type);
    return { ...item, ...(isBlock ? { attrs: { blockId: id(count++), ...item.attrs } } : {}), ...(item.content ? { content: item.content.map(withIds) } : {}) };
  };
  const cell = (type: string, attrs: Record<string, unknown>, ...content: Json[]) => node(type, attrs, ...content);
  return withIds(
    node(
      "doc", {},
      node("heading", { level: 1, textAlign: "center" }, text("Tidal Civics")),
      node("heading", { level: 2 }, text("Second")),
      node("heading", { level: 3 }, text("Third")),
      node("paragraph", { textAlign: "right", aiMade: true, sourceBlockIds: Array.from({ length: 64 }, (_, index) => id(500 + index)) }, text("Made from the note")),
      node("paragraph", { textAlign: "somewhere-new", aiMade: true, sourceSegments: Array.from({ length: 8 }, (_, file) => `${id(900 + file)}:${Array.from({ length: 8 }, (_, index) => index * 2 + 1).join(",")}`).join(";") }, text("Made from the transcript")),
      p(
        text("all", "bold", "italic", "underline", "strike", "code", ["link", href], ["highlight", { color: "yellow" }], ["textStyle", { color: "blue" }], "superscript"),
        text("2", "subscript"), text(" plain highlight", ["highlight", {}]), text(" new colour", ["textStyle", { color: "teal-new" }]), text("code and bold", "code", "bold"),
        node("hardBreak"), "x ", node("inlineMath", { latex: "v = \\frac{d}{t}" }), " ", node("lessonChip", { lessonId: id(1) }), " ", node("pageChip", { pageId: id(2), targetBlockId: id(3) }), node("pageChip", { pageId: id(4), targetPart: `pdf:${id(5)}:17`, targetArea: "120,430" }), " 👩‍🔬",
      ),
      p(),
      node("bulletList", {}, node("listItem", {}, p("one"), node("bulletList", {}, node("listItem", {}, p("in one")))), node("listItem", {}, p("two"))),
      node("orderedList", { start: 3, type: "a" }, node("listItem", {}, p("third"))),
      node("orderedList", {}, node("listItem", {}, p("first"))),
      node("taskList", {}, node("taskItem", { checked: true }, p("done"), node("taskList", {}, node("taskItem", {}, p("below")))), node("taskItem", {}, p("open"))),
      node(
        "details", {},
        node("detailsSummary", {}, text("What is a tide?")),
        node(
          "detailsContent", {},
          p("The sea rises."),
          node(
            "table", {},
            // Cells that name their column, and some that do not.
            node("tableRow", {}, cell("tableHeader", { colwidth: [120], background: "blue", column: id(700) }, p("Name")), cell("tableHeader", { colspan: 2, colwidth: [80, 90], align: "center", column: id(701) }, p("Readings"))),
            node("tableRow", {}, cell("tableCell", { rowspan: 2, colwidth: [120], background: "plum-new", column: id(700) }, p("Harbour")), cell("tableCell", { colwidth: [80], align: "right" }, node("bulletList", {}, node("listItem", {}, p("high ", node("inlineMath", { latex: "h_1" }))))), cell("tableCell", { colwidth: [90] }, node("blockMath", { latex: "x^2" }))),
            node("tableRow", {}, cell("tableCell", { colwidth: [80] }, node("codeBlock", {}, text("a = 1"))), cell("tableCell", { colwidth: [90] }, p("low"))),
          ),
          node("table", {}, node("tableRow", {}, cell("tableHeader", { rowspan: 2 }, p("Tall")), cell("tableCell", {}, p("a"))), node("tableRow", {}, cell("tableCell", {}, p("b"))), node("tableRow", {}, cell("tableCell", { colspan: 2, align: "align-new" }, p("wide")))),
        ),
      ),
      ...["note", "definition", "formula", "exam-tip", "warning", "kind-new"].map((kind) => node("callout", { kind }, p(`A ${kind}`))),
      node("blockquote", {}, p("Quoted"), p("twice")),
      node("codeBlock", { language: "python" }, text("def tide(h):\n    return h * 2  # twice a day")),
      node("codeBlock", { language: "language-new" }, text("?")),
      node("blockMath", { latex: "\\int_0^1 x\\,dx" }),
      node("image", { attachmentId: id(5), alt: "A pier at low tide", caption: "The pier. ".repeat(50), width: 60, textAlign: "center" }),
      node("image", { attachmentId: id(6) }),
      node("fileAttachment", { attachmentId: id(7) }),
      node("fileAttachment", { attachmentId: id(20), width: 10 }), // a video
      node("fileAttachment", { attachmentId: id(21), width: 100 }), // a PDF: ignored, kept
      node("embedBlock", { url: "https://www.youtube.com/watch?v=abcdefghijk&t=90", view: "frame", height: 160, title: "Tides in one minute ".repeat(15) }),
      node("embedBlock", { url: "https://example.org/tides?year=2026#harbour" }),
      node("embedBlock", { url: "https://example.org/map", view: "hologram-new", height: 2_000 }),
      node("horizontalRule"),
      node("pageBreak"),
      node("cueBlock", {}, node("cuePrompt", {}, text("Why two tides?")), node("cueNotes", {}, p("The Moon pulls."), node("bulletList", {}, node("listItem", {}, p("and the Sun"))))),
      node("examLink", { examId: id(8) }),
      node("homeworkBlock", { taskId: id(10) }, p("Notes under the title"), node("taskList", {}, node("taskItem", { checked: true }, p("page 42")))),
      node("homeworkBlock", { taskId: id(11) }),
      node("flashcardBlock", { cardId: id(12) }),
      node("quizBlock", { quizId: id(13) }),
      node("mindMapBlock", { aiMade: true, sourceBlockIds: [id(100)], sourceSegments: `${id(9)}:0` }, node("bulletList", {}, node("listItem", {}, p("Tides"), node("bulletList", {}, node("listItem", {}, p("spring")))))),
      node("mindMapBlock", {}, node("bulletList", {}, node("listItem", {}, p("left"))), node("bulletList", {}, node("listItem", {}, p("right")))),
      node("mindMapBlock"),
      node("details", {}, node("detailsSummary"), node("detailsContent")),
      node("cueBlock", {}, node("cuePrompt"), node("cueNotes")),
      node("table", {}, node("tableRow", {}, cell("tableHeader", {}), cell("tableCell", {}))),
      node("aiPageBlock", { attachmentId: id(14) }),
      node("audioBlock", { attachmentId: id(15) }),
      node("recordingBlock", { transcriptId: id(16) }),
      node("documentBlock", { pageId: id(17), targetPart: `pdf:${id(5)}:3`, targetArea: "0,100,1000,250" }),
      node("documentBlock", { pageId: id(19) }),
      node("inkBlock", { inkId: id(18) }),
      p("The end"),
    ),
  );
};

/** The page of the approved picture. */
export const literature = (taskId: string): Json =>
  node(
    "doc", {},
    p("Literatúra sa podľa spôsobu vyjadrenia delí na tri druhy. Rozhoduje, či autor vyjadruje pocity, rozpráva príbeh, alebo necháva hovoriť postavy."),
    node("heading", { level: 2 }, text("Čo vedieť na test")),
    node("taskList", {}, node("taskItem", { checked: true }, p("Vysvetliť rozdiel medzi lyrikou a epikou")), node("taskItem", {}, p("Určiť literárny druh podľa krátkej ukážky"))),
    p(),
    node(
      "table", {},
      node("tableRow", {}, ...["Druh", "Ako ho spoznám", "Útvary"].map((value) => node("tableHeader", {}, p(value)))),
      ...[
        ["Lyrika", "Vyjadruje pocity a nálady, nemá dej", "óda, elégia, sonet"],
        ["Epika", "Rozprávač podáva príbeh, má dej", "balada, poviedka, román"],
        ["Dráma", "Dej vzniká v dialógoch postáv", "tragédia, komédia, činohra"],
      ].map((row) => node("tableRow", {}, ...row.map((value) => node("tableCell", {}, p(value))))),
    ),
    node("callout", { kind: "note" }, p("Balada má znaky viacerých druhov. Má dej ako epika, náladu ako lyrika a dialógy ako dráma.")),
    ...(taskId ? [node("homeworkBlock", { taskId })] : []),
  );

/** `size` blocks of the kinds a long note has, for measuring. */
export const longNote = (size: number): Json =>
  {
  const own = (number: number) => ({ blockId: id(10_000 + number) });
  const line = (index: number) => ({ ...p(`Line ${index} of a long note about the tides of an invented harbour.`), attrs: own(index * 3) });
  return node(
    "doc", {},
    ...Array.from({ length: size }, (_, index) =>
      index % 25 === 0 ? node("heading", { level: 2, ...own(index * 3) }, text(`Part ${index / 25 + 1}`)) : index % 10 === 0 ? node("taskList", own(index * 3 + 1), node("taskItem", own(index * 3 + 2), line(index))) : line(index),
    ),
  );
};

/** As one stored update. */
export function encode(schema: Schema, json: Json): Uint8Array {
  schema.nodeFromJSON(json).check();
  return Y.encodeStateAsUpdate(prosemirrorJSONToYDoc(schema, json, FIELD));
}
