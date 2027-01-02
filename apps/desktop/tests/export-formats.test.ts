// Word, plain text and HTML out (docs/specs/EDITOR.md §7.4), each from the note with every block.
import "./dom.ts";
import assert from "node:assert/strict";
import { test } from "node:test";
import { inflateRawSync } from "node:zlib";
import type { Node } from "@tiptap/pm/model";

const { toText } = await import("../src/lib/formats/text.ts");
const { toHtml } = await import("../src/lib/formats/html.ts");
const { assertOpens, toDocx } = await import("../src/lib/formats/docx.ts");
const { exportNote, forWord, orientation } = await import("../src/lib/formats/files.ts");
const { blocks, schemaOf } = await import("../src/lib/editor/schema.ts");
const { everyBlock, longNote } = await import("./fixtures.ts");
type Facts = Parameters<typeof toText>[1];

const schema = schemaOf(blocks({ words: (key: string) => key }));
const every = () => schema.nodeFromJSON(everyBlock());
const PIXEL = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
const facts: Facts = {
  word: (key, ...args) => [key, ...args].join(" "),
  file: (id) => (id ? "a (1).png" : undefined),
  title: "Every <block>",
  language: "sk",
  picture: () => ({ url: PIXEL, width: 400, height: 200 }),
};
/** Every word of the note, and every formula. */
const words = (doc: Node) => {
  const all = new Set<string>();
  doc.descendants((node) => void (node.isText ? node.text!.split(/\s+/).forEach((word) => word && all.add(word)) : node.attrs.latex && all.add(node.attrs.latex)));
  return [...all];
};
const STAND_INS = ["flashcardBlock", "quizBlock", "mindMapBlock", "documentBlock", "inkBlock", "homeworkBlock", "examLink", "lessonChip", "pageChip"];

test("plain text: every block leaves words or a named loss", async () => {
  const doc = every();
  const { data, lost } = await toText(doc, facts);
  const text = data as string;
  for (const word of words(doc)) assert.ok(text.includes(word), word);
  for (const name of STAND_INS) assert.ok(text.includes(`editor.block.${name}`), name);
  assert.match(text, /^Every <block>\n\nTidal Civics\n/);
  assert.match(text, /^- one\n {2}- in one\n- two$/m);
  assert.match(text, /^3\. third$/m);
  assert.match(text, /^\[x\] done\n {4}\[ \] below\n\[ \] open$/m);
  assert.match(text, /Name \| Readings \|$/m);
  assert.match(text, /\(https:\/\/example\.org\/tides\)/);
  assert.match(text, /def tide\(h\):\n {4}return h \* 2/);
  assert.match(text, /a \(1\)\.png: A pier at low tide/);
  assert.deepEqual(lost.sort(), ["ai", "attached", "blocks", "look", "school", "tables", "targets"]);
});

test("HTML: one file, every block, no script and nothing from elsewhere", async () => {
  const doc = every();
  const { data, lost } = await toHtml(doc, facts);
  const html = data as string;
  const page = new DOMParser().parseFromString(html, "text/html");
  for (const word of words(doc)) assert.ok(page.documentElement.textContent.includes(word), word);
  for (const name of STAND_INS) assert.ok(html.includes(`editor.block.${name}`), name);
  assert.doesNotMatch(html, /<script|<iframe|<link|@import|url\(/i);
  assert.ok([...page.querySelectorAll("[src]")].every((item) => item.getAttribute("src")!.startsWith("data:")));
  assert.equal(page.querySelector("title")!.textContent, "Every <block>");
  assert.equal(page.querySelectorAll("img").length, 2);
  assert.ok(page.querySelector('th[colspan="2"]') && page.querySelector('td[rowspan="2"]') && page.querySelector('td[data-color="plum-new"]') === null);
  assert.ok(page.querySelectorAll("math").length >= 4 && page.querySelector("details summary"));
  assert.ok(page.querySelector('a[href^="https://www.youtube.com/"]'));
  assert.deepEqual(lost.sort(), ["ai", "attached", "blocks", "look", "school", "targets"]);
  // Hostile text stays text, and a link that is not safe is none.
  const hostile = schema.nodeFromJSON({ type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: '<script>x()</script>"', marks: [{ type: "link", attrs: { href: "javascript:x()" } }] }] }] });
  assert.doesNotMatch((await toHtml(hostile, facts)).data as string, /<script|javascript:/);
});

/** What the ZIP holds, read from its directory as a program reading it would. */
function unzip(bytes: Uint8Array): Map<string, Buffer> {
  const data = Buffer.from(bytes);
  const end = data.length - 22;
  assert.equal(data.readUInt32LE(end), 0x06054b50);
  const files = new Map<string, Buffer>();
  for (let at = data.readUInt32LE(end + 16), i = 0; i < data.readUInt16LE(end + 10); i++) {
    const [method, size, name, local] = [data.readUInt16LE(at + 10), data.readUInt32LE(at + 20), data.readUInt16LE(at + 28), data.readUInt32LE(at + 42)];
    const start = local + 30 + data.readUInt16LE(local + 26) + data.readUInt16LE(local + 28);
    const body = data.subarray(start, start + size);
    files.set(data.toString("utf8", at + 46, at + 46 + name), method ? inflateRawSync(body) : body);
    at += 46 + name;
  }
  return files;
}
function parts(bytes: Uint8Array) {
  const files = unzip(bytes);
  for (const [name, content] of files) {
    if (!/\.(xml|rels)$/.test(name)) continue;
    const parsed = new DOMParser().parseFromString(content.toString("utf8"), "application/xml");
    assert.equal(parsed.getElementsByTagName("parsererror").length, 0, `${name} is not well-formed`);
  }
  return files;
}

test("Word: well-formed parts, heading styles, merged cells, pictures, formulas as text", async () => {
  const doc = every();
  const { data, lost } = await toDocx(doc, facts);
  const files = parts(data as Uint8Array);
  const body = files.get("word/document.xml")!.toString("utf8");
  const read = new DOMParser().parseFromString(body, "application/xml").documentElement.textContent;
  for (const word of words(doc)) assert.ok(read.includes(word) || body.includes(`descr="${word}`), word);
  for (const name of STAND_INS) assert.ok(body.includes(`editor.block.${name}`), name);
  for (const style of ["Title", "Heading1", "Heading2", "Heading3", "Heading4", "Code", "Caption"]) {
    assert.ok(body.includes(`<w:pStyle w:val="${style}"/>`), style);
    assert.ok(files.get("word/styles.xml")!.toString().includes(`w:styleId="${style}"`), style);
  }
  for (const part of ['<w:gridSpan w:val="2"/>', '<w:vMerge w:val="restart"/>', '<w:vMerge w:val="continue"/>', "<w:tblHeader/>", 'r:embed="image1"', "<w:numId w:val=", "☒", "☐", "\\frac{d}{t}"]) assert.ok(body.includes(part), part);
  // The order of the schema: Word refuses another.
  for (const [, properties] of body.matchAll(/<w:rPr>(.*?)<\/w:rPr>/g)) {
    const order = [...properties.matchAll(/<w:(\w+)/g)].map(([, name]) => ["rStyle", "b", "i", "strike", "color", "u", "shd", "vertAlign"].indexOf(name));
    assert.deepEqual(order, [...new Set(order)].sort((x, y) => x - y), properties);
  }
  const relations = files.get("word/_rels/document.xml.rels")!.toString();
  assert.match(relations, /Id="image1"[^>]+Target="media\/image1\.png"/);
  assert.match(relations, /Target="https:\/\/example\.org\/tides" TargetMode="External"/);
  assert.ok(files.has("word/media/image1.png") && files.has("[Content_Types].xml"));
  assert.deepEqual(lost.sort(), ["ai", "attached", "blocks", "formulas", "look", "school", "targets"]);
});

test("Word: characters that XML refuses are left out; a picture that cannot be put in is named", async () => {
  const doc = schema.nodeFromJSON({ type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: "a\u0000\u000B<b>&\uD800\tc" }] }, { type: "image", attrs: { attachmentId: "x" } }] });
  const { data } = await toDocx(doc, { ...facts, picture: () => undefined });
  const body = parts(data as Uint8Array).get("word/document.xml")!.toString("utf8");
  assert.match(body, /a&#60;b&#62;&#38;�/);
  assert.match(body, /<w:tab\/>/);
  assert.match(body, /a \(1\)\.png/);
});

test("pictures are asked for once each and sent as bytes", async () => {
  const asked: string[] = [];
  let sent: unknown[] = [];
  const store = {
    pageFiles: async () => [{ fileName: "a.png", isMissing: false }],
    pagePicture: async (_: string, id: string) => (asked.push(id), PIXEL),
    exportFile: async (...args: unknown[]) => ((sent = args), { status: "cancelled" }),
  } as unknown as Parameters<typeof exportNote>[3];
  const doc = schema.nodeFromJSON({ type: "doc", content: [{ type: "image", attrs: { attachmentId: "p" } }, { type: "image", attrs: { attachmentId: "p" } }] });
  const format = { id: "docx", name: "Word", extension: "docx", pictures: "word" as const, make: toDocx };
  const answer = await exportNote(format, doc, { id: "P", title: "T" }, store, (key) => key, async (url) => ({ url, width: 1, height: 1 }));
  assert.deepEqual([answer.status, asked, sent[2], sent[4]], ["cancelled", ["p"], "docx", true]);
  assert.ok(unzip(Buffer.from(sent[3] as string, "base64")).has("word/media/image2.png"));
});

test("a very long note does not hold up the window", async (context) => {
  const doc = schema.nodeFromJSON(longNote(10_000));
  for (const [name, make] of [["text", toText], ["html", toHtml], ["docx", toDocx]] as const) {
    // The longest stretch in which nothing else could run.
    let [last, longest] = [performance.now(), 0];
    const from = last;
    const beat = () => {
      const now = performance.now();
      longest = Math.max(longest, now - last);
      last = now;
    };
    let isDone = false;
    const tick = () => void (beat(), isDone || setTimeout(tick));
    setTimeout(tick);
    await make(doc, facts);
    beat();
    isDone = true;
    context.diagnostic(`${name}: ${Math.round(longest)} ms longest block, ${Math.round(performance.now() - from)} ms in all`);
    assert.ok(longest < 1_000, `${name} ${longest}`);
  }
});

/** A JPEG's head with an EXIF note that turns it, in either byte order. */
const jpeg = (turn: number, little: boolean) => {
  const two = (value: number) => (little ? [value & 255, value >> 8] : [value >> 8, value & 255]);
  const four = (value: number) => (little ? [...two(value), 0, 0] : [0, 0, ...two(value)]);
  const tiff = [...(little ? [0x49, 0x49] : [0x4d, 0x4d]), ...two(42), ...four(8), ...two(1), ...two(0x0112), ...two(3), ...four(1), ...two(turn), 0, 0, ...four(0)];
  const bytes = [0xff, 0xd8, 0xff, 0xe0, 0, 4, 0, 0, 0xff, 0xe1, 0, tiff.length + 8, 0x45, 0x78, 0x69, 0x66, 0, 0, ...tiff, 0xff, 0xda];
  return `data:image/jpeg;base64,${Buffer.from(bytes).toString("base64")}`;
};

test("Word: a turned photo is drawn upright, one that is not goes in as it is", async (context) => {
  for (let turn = 1; turn <= 8; turn++) for (const little of [true, false]) assert.equal(orientation(jpeg(turn, little)), turn);
  assert.deepEqual([orientation(PIXEL), orientation("data:image/jpeg;base64,/9j/4QAI"), orientation(jpeg(9, true))], [1, 1, 1]);
  const drawn: string[] = [];
  // The browser's picture and canvas; the turned pixels themselves are looked at in the running app (render-check).
  const own = { Image: globalThis.Image, create: document.createElement };
  globalThis.Image = class { naturalWidth = 20; naturalHeight = 40; src = ""; decode = async () => {}; } as unknown as typeof Image;
  document.createElement = (() => ({ getContext: () => ({ drawImage: () => drawn.push("drawn") }), toDataURL: (type: string) => `data:${type};base64,AA==` })) as unknown as typeof document.createElement;
  context.after(() => {
    globalThis.Image = own.Image;
    document.createElement = own.create;
  });
  assert.equal((await forWord(jpeg(1, true))).url, jpeg(1, true));
  for (let turn = 2; turn <= 8; turn++) assert.deepEqual(await forWord(jpeg(turn, false)), { url: "data:image/jpeg;base64,AA==", width: 20, height: 40 });
  assert.equal(drawn.length, 7);
});

test("too large is refused before a picture is read, and a refusal keeps its reason", async () => {
  let asked = 0;
  let refusal = "inUse";
  const store = (byteCount: number) =>
    ({
      pageFiles: async () => [{ fileName: "a.png", isMissing: false, byteCount }],
      pagePicture: async () => (asked++, PIXEL),
      exportFile: async () => ({ status: "refused", reason: refusal }),
    }) as unknown as Parameters<typeof exportNote>[3];
  const image = { type: "image", attrs: { attachmentId: "p" } };
  const doc = schema.nodeFromJSON({ type: "doc", content: [image, image] });
  const format = { id: "html", name: "HTML", extension: "html", pictures: "any" as const, make: toHtml };
  const run = (byteCount: number) => exportNote(format, doc, { id: "P", title: "T" }, store(byteCount), (key) => key);
  assert.deepEqual([await run(80 * 1024 * 1024), asked], [{ status: "failed", reason: "tooLarge" }, 0]);
  assert.deepEqual(await run(10), { status: "failed", reason: "inUse" });
  refusal = "diskFull";
  assert.deepEqual(await run(10), { status: "failed", reason: "diskFull" });
});

test("a link that is not https is named when it is dropped; a broken Word file is not written", async () => {
  const doc = schema.nodeFromJSON({ type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: "old site", marks: [{ type: "link", attrs: { href: "http://example.org" } }] }] }] });
  for (const make of [toHtml, toDocx]) assert.deepEqual((await make(doc, facts)).lost, ["links"]);
  assert.throws(() => assertOpens('<wp:extent cx="-5" cy="1"/>', ""), /size of -5/);
  assert.throws(() => assertOpens('<w:gridCol w:w="0"/>', ""), /size of 0/);
  assert.throws(() => assertOpens('<a:blip r:embed="image2"/>', '<Relationship Id="image1" />'), /image2/);
});

test("Word: 10,000 links are checked without searching a list for each", () => {
  const ids = Array.from({ length: 20_000 }, (_, at) => `link${at + 1}`);
  const body = ids.map((id) => `<w:hyperlink r:id="${id}">`).join("");
  const relations = ids.map((id) => `<Relationship Id="${id}" Type="t" Target="https://example.org/a/long/address/of/a/page"/>`).join("");
  const begun = performance.now();
  assertOpens(body, relations);
  assert.ok(performance.now() - begun < 500, `${Math.round(performance.now() - begun)} ms`);
});

// Fails when toDocx no longer takes the last look: nothing else stands in the way of this width.
test("Word: toDocx itself refuses a file with a size that Word would not open", async () => {
  const cell = (attrs: object) => ({ type: "tableCell", attrs, content: [{ type: "paragraph" }] });
  const doc = schema.nodeFromJSON({ type: "doc", content: [{ type: "table", content: [{ type: "tableRow", content: [cell({ colwidth: [100] }), cell({})] }] }] });
  // Set past the schema's own check of a width.
  doc.child(0).child(0).child(0).attrs.colwidth[0] = -100;
  await assert.rejects(toDocx(doc, facts), /A size of -/);
});

test("HTML: a number in a formula is never broken over two lines", async () => {
  const doc = schema.nodeFromJSON({ type: "doc", content: [{ type: "blockMath", attrs: { latex: "12345670" } }] });
  assert.ok(((await toHtml(doc, facts)).data as string).includes("math{overflow-wrap:normal;word-break:normal;white-space:nowrap}"));
});

/** A PNG's head with an eXIf note, before the pixels. */
const png = (turn: number) => {
  const tiff = [0x4d, 0x4d, 0, 42, 0, 0, 0, 8, 0, 1, 1, 0x12, 0, 3, 0, 0, 0, 1, 0, turn, 0, 0, 0, 0, 0, 0];
  const chunk = (name: string, data: number[]) => [0, 0, 0, data.length, ...Buffer.from(name), ...data, 0, 0, 0, 0];
  return `data:image/png;base64,${Buffer.from([0x89, 0x50, 0x4e, 0x47, 13, 10, 26, 10, ...chunk("IHDR", new Array(13).fill(0)), ...chunk("eXIf", tiff), ...chunk("IDAT", [0])]).toString("base64")}`;
};

test("Word: a PNG with a turn note is read as turned and drawn upright, as PNG", async (context) => {
  for (let turn = 1; turn <= 8; turn++) assert.equal(orientation(png(turn)), turn);
  const own = { Image: globalThis.Image, create: document.createElement };
  globalThis.Image = class { naturalWidth = 20; naturalHeight = 40; src = ""; decode = async () => {}; } as unknown as typeof Image;
  document.createElement = (() => ({ getContext: () => ({ drawImage: () => {} }), toDataURL: (type: string) => `data:${type};base64,AA==` })) as unknown as typeof document.createElement;
  context.after(() => {
    globalThis.Image = own.Image;
    document.createElement = own.create;
  });
  assert.equal((await forWord(png(1))).url, png(1));
  assert.equal((await forWord(png(6))).url, "data:image/png;base64,AA==");
});
