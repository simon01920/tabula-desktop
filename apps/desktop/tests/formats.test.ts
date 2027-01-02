// Markdown out and in (docs/specs/EDITOR.md §7.2, SECURITY §6).
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import type { Node } from "@tiptap/pm/model";
import * as Y from "yjs";

const { toMarkdown } = await import("../src/lib/formats/export.ts");
const { fromMarkdown } = await import("../src/lib/formats/import.ts");
const { importFile, exportNote } = await import("../src/lib/formats/files.ts");
const { lex, within, MOST_TOKENS } = await import("../src/lib/formats/lex.ts");
const { chromeKey } = await import("../src/lib/formats/keys.ts");
const { createEditor, contentOf } = await import("../src/lib/editor/editor.ts");
const { blocks, schemaOf, foreign } = await import("../src/lib/editor/schema.ts");
const { MOST_BYTES } = await import("../src/lib/editor/large.ts");
const { everyBlock } = await import("./fixtures.ts");

type Json = ReturnType<typeof everyBlock>;
const schema = schemaOf(blocks({ words: (key: string) => key }));
const facts = { word: (key: string, ...args: string[]) => [key, ...args].join(" "), file: (id: string) => (id ? "a (1).png" : undefined) };
const out = (doc: Node) => toMarkdown(doc, facts);
async function read(text: string): Promise<Json> {
  const answer = await fromMarkdown(text, schema);
  assert.ok("doc" in answer, JSON.stringify(answer));
  return answer.doc as Json;
}
/** Without what Markdown never carries: block IDs. Defaults are as good as absent (EDITOR_SCHEMA). */
const plain = (node: Json): unknown => ({
  type: node.type,
  text: node.text,
  marks: node.marks?.map((mark) => [mark.type, mark.attrs?.href, mark.attrs?.color].filter(Boolean).join(" ")).sort(),
  attrs: Object.fromEntries(Object.entries(node.attrs ?? {}).filter(([key, value]) => key !== "blockId" && value !== null && value !== (key === "colspan" || key === "rowspan" || key === "start" ? 1 : false) && !(key === "start" && value === 1))),
  content: node.content?.map(plain),
});
const node = (type: string, attrs?: object, ...content: object[]) => ({ type, ...(attrs ? { attrs } : {}), ...(content.length ? { content } : {}) }) as Json;
const text = (value: string, ...marks: (string | object)[]) => ({ type: "text", text: value, ...(marks.length ? { marks: marks.map((mark) => (typeof mark === "string" ? { type: mark } : mark)) } : {}) }) as Json;
const p = (...content: (string | object)[]) => node("paragraph", undefined, ...content.map((item) => (typeof item === "string" ? text(item) : item)));
const docOf = (...content: Json[]) => schema.nodeFromJSON(node("doc", undefined, ...content));

/** Everything Markdown can say. */
const EXPRESSIBLE = () =>
  docOf(
    node("heading", { level: 2 }, text("Tides # 1 #")),
    p("Signs: * _ ` [x] <b> ~ $5 and $10 = == a=b # - + 1. | \\ &amp; www.example.org a@b.sk https://example.org/x"),
    p(text("bold ", "bold"), text("both", "bold", "italic"), " ", text("struck", "strike"), " ", text("under", "underline"), " ", text("x", "superscript"), text("2", "subscript"), " ", text("lit", "highlight"), " ", text("a`b", "code"), " ", text("here", { type: "link", attrs: { href: "https://example.org/a_(b)" } })),
    p("# not a heading"),
    p("- not a list"),
    p("12) not a list"),
    p("> not a quote"),
    p("one", { type: "hardBreak" }, "--- not a rule"),
    p("mass ", node("inlineMath", { latex: "E = mc^2" }), " and ", node("inlineMath", { latex: "\\ce{H2O}" })),
    node("bulletList", undefined, node("listItem", undefined, p("a"), node("orderedList", { start: 3 }, node("listItem", undefined, p("c")), node("listItem", undefined, p("d"), p("its second line")))), node("listItem", undefined, node("codeBlock", undefined, text("first")))),
    node("bulletList", undefined, node("listItem", undefined, p("a second list"))),
    node("taskList", undefined, node("taskItem", { checked: true }, p("done")), node("taskItem", undefined, p("open")), node("taskItem", { checked: true }, p())),
    node("details", undefined, node("detailsSummary", undefined, text("What is a tide?")), node("detailsContent", undefined, p("The sea."), node("details", undefined, node("detailsSummary", undefined, text("Deeper")), node("detailsContent")))),
    node("callout", { kind: "exam-tip" }, p("Learn this."), node("bulletList", undefined, node("listItem", undefined, p("and this")))),
    node("blockquote", undefined, p("[!note] not a callout")),
    node("codeBlock", { language: "python" }, text("x = '```'\n\n$y$ <u>z</u>\n```")),
    node("blockMath", { latex: "\\sum_{i=1}^n i\n= \\frac{n(n+1)}{2}" }),
    node("horizontalRule"),
    node("pageBreak"),
    node("table", undefined, node("tableRow", undefined, node("tableHeader", { align: "right" }, p("a|b")), node("tableHeader", undefined, p(text("x", "bold")))), node("tableRow", undefined, node("tableCell", { align: "right" }, p("1", { type: "hardBreak" }, "2")), node("tableCell", undefined, p()))),
    node("table", undefined, node("tableRow", undefined, node("tableHeader", { colspan: 2 }, p("Merged"))), node("tableRow", undefined, node("tableCell", undefined, p("l"), p("l2")), node("tableCell", undefined, p(text("r", "italic"))))),
  );

test("what Markdown can say survives the round trip", async () => {
  const doc = EXPRESSIBLE();
  doc.check();
  const { text: markdown, lost } = out(doc);
  assert.deepEqual(plain(await read(markdown)), plain(doc.toJSON()), markdown);
  assert.deepEqual(lost, []);
});

test("every block of the schema leaves a line or a named loss, and comes back as a note", async () => {
  const doc = schema.nodeFromJSON(everyBlock());
  const { text: markdown, lost, files } = out(doc);
  for (const name of ["flashcardBlock", "quizBlock", "mindMapBlock", "documentBlock", "inkBlock"]) assert.ok(markdown.includes(`editor.block.${name}`), name);
  for (const name of ["homeworkBlock", "examLink"]) assert.ok(markdown.includes(`editor.block.${name}`), name);
  for (const name of ["lessonChip", "pageChip"]) assert.ok(markdown.includes(`editor.block.${name}`), name);
  assert.deepEqual(lost.sort(), ["ai", "blocks", "empty", "look", "school", "tables", "targets"]);
  assert.ok(files.length >= 3 && files.every((file) => markdown.includes(encodeURI(`assets/${file.name}`).replace(/%20/g, " "))), markdown);
  // No word of the note is dropped.
  const again = JSON.stringify(await read(markdown));
  doc.descendants((child) => void (child.isText && child.text!.split(/\s+/).forEach((word) => assert.ok(again.includes(JSON.stringify(word).slice(1, -1)), word))));
  // A second trip changes nothing: what was readable stays readable.
  const second = out(schema.nodeFromJSON(await read(markdown))).text;
  assert.equal(out(schema.nodeFromJSON(await read(second))).text, second);
});

test("a homework block, an exam and a missing file are written from their records", async () => {
  const doc = docOf(node("homeworkBlock", { taskId: "t" }, p("page 12")), node("examLink", { examId: "e" }), node("image", { attachmentId: "gone", alt: "a pier", caption: "The pier" }));
  const { text: markdown, lost, files } = toMarkdown(doc, { ...facts, file: () => undefined, task: () => ({ title: "Read ch. 3", done: true, due: "2027-02-10" }), exam: () => "Tides, 2027-03-01" });
  assert.match(markdown, /^- \[x\] Read ch\. 3 formats\.due 2027-02-10\n\n {2}page 12$/m);
  assert.match(markdown, /editor\.block\.examLink: Tides, 2027-03-01/);
  assert.match(markdown, /\\\[editor\.block\.image\\\] a pier\n\nThe pier/);
  assert.deepEqual(files, []);
  assert.ok(lost.includes("files"));
});

test("block IDs are new and unique, front matter goes, headings stop at 3", async () => {
  const doc = await read("---\ntitle: secret\n---\n##### deep\n\n- a\n- b\n");
  const ids: string[] = [];
  const visit = (item: Json) => {
    if (item.attrs?.blockId) ids.push(item.attrs.blockId as string);
    item.content?.forEach(visit);
  };
  visit(doc);
  assert.equal(ids.length, 6);
  assert.equal(new Set(ids).size, 6);
  assert.equal(doc.content![0].attrs!.level, 3);
  assert.doesNotMatch(JSON.stringify(doc), /secret/);
});

test("hostile files: nothing runs, nothing loads, only safe links", async () => {
  const hostile = [
    `<script>fetch("https://evil.example")</script>`,
    `<img src=x onerror="alert(1)"> inline <iframe src="https://evil.example"></iframe> <u onclick="x()">no</u>`,
    `[js](javascript:alert(1)) [data](data:text/html,x) <javascript:alert(2)> [file](file:///C:/secret.txt) [http](http://example.org)`,
    `![pixel](https://example.org/p.png) ![local](../../secret/key.png) [ok](https://user:pass@example.org/)`,
    `<table><tr><td><script>x()</script><img src="https://evil.example/i" alt="cell"><a href="javascript:x()">j</a></td></tr></table>`,
    `<details><summary><img src=y onerror=z()></summary>\n\n<object data="x"></object>\n\n</details>`,
    `<!-- <script>comment()</script> -->`,
  ].join("\n\n");
  const doc = await read(hostile);
  const types = new Set<string>();
  const links: string[] = [];
  const visit = (item: Json) => {
    types.add(item.type);
    for (const mark of item.marks ?? []) if (mark.attrs?.href) links.push(mark.attrs.href as string);
    item.content?.forEach(visit);
  };
  visit(doc);
  for (const type of ["image", "embedBlock", "fileAttachment"]) assert.ok(!types.has(type), type);
  assert.deepEqual([...new Set(links)].sort(), ["https://example.org/", "https://example.org/p.png"]);
  const json = JSON.stringify(doc);
  assert.match(json, /<script>/); // as text
  assert.match(json, /local|secret\/key\.png/);
  // The note's view makes no element of it either.
  const held = new Y.Doc();
  const editor = createEditor(held, { words: (key) => key }, { element: document.body.appendChild(document.createElement("div")) });
  editor.commands.setContent(doc);
  assert.equal(editor.view.dom.querySelectorAll("script, img:not(.ProseMirror-separator), iframe, object").length, 0);
  assert.equal(foreign(contentOf(held), schema), undefined);
  editor.destroy();
});

test("too large, too deep, too wide and not text are refused whole", async () => {
  const refused = async (source: string) => ((await fromMarkdown(source, schema)) as { refused?: string }).refused;
  assert.equal(await refused("a".repeat(MOST_BYTES + 1)), "large");
  assert.equal(await refused("á".repeat(MOST_BYTES / 2 + 1)), "large");
  assert.equal(await refused("a\n\n".repeat(10_001)), "large");
  assert.equal(await refused(`${">".repeat(5_000)} x`), "nested");
  assert.equal(await refused("- > ".repeat(100_000)), "nested");
  assert.equal(await refused(Array.from({ length: 200 }, (_, at) => `${"  ".repeat(at)}- x`).join("\n")), "nested");
  assert.equal(await refused(`${"<details><summary>s</summary>\n\n".repeat(200)}${"\n\n</details>".repeat(200)}`), "nested");
  assert.equal(await refused(`${"|a".repeat(3_000)}|\n${"|-".repeat(3_000)}|\n`), "table");
  assert.equal(await refused(`${"|a".repeat(100)}|\n${"|-".repeat(100)}|\n${"|b|\n".repeat(60)}`), "table");
  assert.equal(await refused("a\0b"), "binary");
});

test("the parser is bounded: by tokens, by HTML, and by a time limit in its worker", async () => {
  const refused = (source: string) => (lex(source) as { refused?: string }).refused;
  assert.equal(refused("*a* ".repeat(MOST_TOKENS)), "large");
  assert.equal(refused(`<table><tr><td>${"x".repeat(400_000)}</td></tr></table>`), "table");
  assert.equal(refused(`<table><tr>${"<td>a</td>".repeat(1_001)}</tr></table>`), "table");
  // A code block that shows another fence changes nothing about what follows or what it holds.
  const code = `\`\`\`\n~~~\n${"x = 1\n".repeat(15_000)}\`\`\``;
  assert.equal(refused(code), undefined);
  assert.equal(refused("- one item of a long list\n".repeat(3_000)), undefined);
  // A worker that does not answer in time is ended, and the file refused.
  let ended = 0;
  const silent = { postMessage() {}, terminate: () => void ended++, onmessage: null, onerror: null };
  const start = Date.now();
  assert.deepEqual(await within(silent, "x", 50), { refused: "slow" });
  assert.equal(ended, 1);
  assert.ok(Date.now() - start < 1_000);
  const quick = { ...silent, postMessage(this: { onmessage: ((event: MessageEvent) => void) | null }, source: string) { this.onmessage!({ data: lex(source) } as MessageEvent); } };
  assert.ok("tokens" in (await within(quick, "# a", 1_000)));
  assert.deepEqual(await fromMarkdown("a", schema, async () => ({ refused: "slow" })), { refused: "slow" });
});

test("front matter is only a closed block of data at the very top", async () => {
  const words = async (source: string) => JSON.stringify(await fromMarkdown(source, schema));
  for (const kept of ["---\nPrvá časť poznámok\n---\nDruhá časť", "---\n\nNote: one\n---\ntwo", "---\nNote: one\nand a sentence\n---\ntwo", "---\nPrvá: never closed"]) assert.match(await words(kept), /Prvá|one|never/, kept);
  assert.doesNotMatch(await words(kept2), /secret/);
  assert.match(await words(kept2), /"frontMatter":true/);
  assert.doesNotMatch(await words("# a"), /frontMatter/);
});
const kept2 = "---\ntitle: secret\ntags:\n  - secret\n# secret\n---\nbody";

test("inline formatting, formulas and leading space come back as they were", async () => {
  const cases: [string, Json][] = [
    ["overlap", p(text("a", "bold"), text("b", "bold", "italic"), text("c", "italic"))],
    ["touching letters", p("new colour", text("code and bold", "bold", "code"))],
    ["punctuation", p("a", text("(x)", "bold"), "b")],
    ["bar in a formula of a table", node("table", undefined, node("tableRow", undefined, node("tableHeader", undefined, p(node("inlineMath", { latex: "\\vert{}x\\vert{}" }))), node("tableHeader", undefined, p("a\\|b"))))],
    ["indented", p("    four spaces")],
    ["tab", p("\ttab")],
    ["formula before a digit", p(node("inlineMath", { latex: "x" }), "3")],
    ["break at the end", p("a", { type: "hardBreak" })],
    ["closing tags as text", node("details", undefined, node("detailsSummary", undefined, text("</summary>")), node("detailsContent", undefined, p("</details>"), node("codeBlock", undefined, text("</details>"))))],
    ["empty code", node("codeBlock")],
  ];
  for (const [name, content] of cases) {
    const doc = docOf(content);
    const { text: markdown } = out(doc);
    assert.deepEqual(plain(schema.nodeFromJSON(await read(markdown)).toJSON()), plain(doc.toJSON()), `${name}: ${markdown}`);
  }
  const table = docOf(node("table", undefined, node("tableRow", undefined, node("tableHeader", undefined, p(node("inlineMath", { latex: "|x| \\| y" }))))));
  assert.deepEqual((await read(out(table).text)).content![0].content![0].content![0].content![0].content, [{ type: "inlineMath", attrs: { latex: "\\vert{}x\\vert{} \\Vert{} y" } }]);
});

test("toggles inside lists and quotes inside toggles come back, three deep", async () => {
  const toggle = (title: string, ...content: Json[]) => node("details", undefined, node("detailsSummary", undefined, text(title)), node("detailsContent", undefined, ...content));
  const list = (...content: Json[]) => node("bulletList", undefined, node("listItem", undefined, p("item"), ...content));
  const cases: [string, Json][] = [
    ["toggle, list, toggle", toggle("a", list(toggle("b", p("inside"))), p("after"))],
    ["toggle, quote, toggle", toggle("a", node("blockquote", undefined, toggle("b", p("inside"))), p("after"))],
    ["three deep", toggle("a", list(node("blockquote", undefined, toggle("b", list(toggle("c", p("deep"))), p("middle")))), p("after"))],
  ];
  for (const [name, content] of cases) {
    const doc = docOf(content);
    const { text: markdown } = out(doc);
    assert.deepEqual(plain(await read(markdown)), plain(doc.toJSON()), `${name}: ${markdown}`);
  }
  // Written on one line by other programs.
  assert.deepEqual(plain(await read("<details><summary>a</summary>b</details>")), plain(docOf(toggle("a", p("b"))).toJSON()));
});

test("an array in a table keeps its bars, and an address is written once", async () => {
  const latex = "\\begin{array}{c|c}a&b\\end{array}";
  const doc = docOf(node("table", undefined, node("tableRow", undefined, node("tableHeader", undefined, p(node("inlineMath", { latex }))))));
  const { text: markdown, lost } = out(doc);
  assert.ok(markdown.includes("{c|c}") && lost.includes("tables"), markdown);
  assert.deepEqual(plain(await read("http://example.org www.example.org")), plain(docOf(p("http://example.org www.example.org")).toJSON()));
});

test("a picture in a table is linked and copied, and every loss is named", async () => {
  const cell = (...content: Json[]) => node("tableCell", undefined, ...content);
  const doc = docOf(
    node("table", undefined, node("tableRow", undefined, cell(node("image", { attachmentId: "pic", alt: "a pier", caption: "Low tide" })), cell(p(node("lessonChip", { lessonId: "l" }), text("lit", "highlight"))), cell(node("codeBlock", undefined, text("a\n\n\nb"))))),
    node("paragraph", { aiMade: true }, text("made")),
    p(),
  );
  const { text: markdown, files, lost } = toMarkdown(doc, { ...facts, folder: "F", lesson: () => "Maths" });
  assert.deepEqual(files.map((file) => file.id), ["pic"]);
  assert.match(markdown, /<a href="F\/pic-a \(1\)\.png">a \(1\)\.png<\/a> a pier\. Low tide/);
  assert.match(markdown, /@Maths/);
  assert.match(markdown, /a&#10;&#10;&#10;b/);
  for (const key of ["tables", "ai", "empty", "school"]) assert.ok((lost as string[]).includes(key), key);
  assert.match(JSON.stringify(await read(markdown)), /a\\n\\n\\nb/);
});

test("Escape leaves focus mode from the text, after what is open; Ctrl+P never reaches the web view", async () => {
  const key = (name: string, more: object = {}) => ({ key: name, ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, isComposing: false, defaultPrevented: true, ...more });
  const state = (isOpen = false, isFocusMode = true) => ({ isFocusMode, isMac: false, isOpen: () => isOpen });
  assert.equal(chromeKey(key("Escape"), state()), "leave");
  assert.equal(chromeKey(key("Escape"), state(true)), undefined);
  assert.equal(chromeKey(key("Escape"), state(false, false)), undefined);
  assert.equal(chromeKey(key("p", { ctrlKey: true }), state(true)), "swallow");
  assert.equal(chromeKey(key("p", { ctrlKey: true }), state()), "print");
  assert.equal(chromeKey(key("F", { ctrlKey: true, shiftKey: true }), state()), "toggle");
});

test("the export names a folder that Rust fills in", async () => {
  let sent: unknown[] = [];
  const store = { pageFiles: async () => [{ fileName: "a.png", isMissing: false }], exportFile: async (...args: unknown[]) => ((sent = args), { status: "done" }) };
  const markdownFormat = { id: "md", name: "Markdown", extension: "md", make: (doc: Node, f: Parameters<typeof toMarkdown>[1]) => (({ text, files, lost }) => ({ data: text, files, lost }))(toMarkdown(doc, f)) };
  await exportNote(markdownFormat, docOf(node("image", { attachmentId: "abc" })), { id: "P", title: "T" }, store as unknown as Parameters<typeof exportNote>[3], (k) => k);
  const [, , extension, markdown, isBinary, folder] = sent as string[];
  assert.deepEqual([extension, isBinary], ["md", false]);
  assert.match(folder, /^[0-9a-f-]{36}$/);
  assert.ok(markdown.includes(`(<${folder}/abc-a.png>)`), markdown);
});

test("an imported file is a new page, written at once, or nothing at all", async () => {
  const log: string[] = [];
  let answer = "stored";
  const store = {
    createPage: async (form: { title: string; subjectId: string | null }) => (log.push(`create ${form.title} ${form.subjectId}`), { status: "saved", id: "P" }),
    openNote: async () => ({ status: "editor", session: "S", updates: [], recovered: 0 }),
    writeNote: async (_: string, first: number, operations: { update: string }[]) => {
      const doc = new Y.Doc();
      Y.applyUpdate(doc, Uint8Array.from(Buffer.from(operations[0].update, "base64")));
      log.push(`write ${first} ${operations.length} ${contentOf(doc).length}`);
      return { status: answer, stored: 1 };
    },
    closeNote: async () => log.push("close"),
    deletePage: async () => log.push("delete"),
    purgePage: async () => log.push("purge"),
  } as unknown as Parameters<typeof importFile>[4];
  const run = (content: BlobPart, name = "Tides.md") => importFile(new File([content], name), "SUB", "sk", schema, store);

  assert.deepEqual(await run("# a\n\nb"), { id: "P" });
  assert.deepEqual(log.splice(0), ["create Tides SUB", "write 0 1 2", "close"]);
  assert.deepEqual(await run(new Uint8Array([0xff, 0xfe, 0x41])), { refused: "binary" });
  assert.deepEqual(await run(new Uint8Array(MOST_BYTES + 1)), { refused: "large" });
  assert.deepEqual(log.splice(0), []);
  answer = "refused";
  assert.deepEqual(await run("b"), { refused: "failed" });
  assert.deepEqual(log.splice(0), ["create Tides SUB", "write 0 1 1", "close", "delete", "purge"]);
  assert.deepEqual(await run(""), { id: "P" });
  assert.deepEqual(log.splice(0), ["create Tides SUB"]);
});
