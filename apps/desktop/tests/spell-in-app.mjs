// Spell-check in the running app: dictionaries fetched from this computer, marks in a note, their menu, own words, Settings. The dictionaries
// are made here and hold the right words of the test's own note, so nothing is downloaded from anywhere.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { answerWith, makeNote, update } from "./notes-in-app.mjs";

const shots = join(import.meta.dirname, "../../../.work/spell-shots");
const SOURCE = "https://example.org/dictionary";
const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");

/** As `tools/dictionaries` writes it. `padding`: a licence text as long as a real pack is, so that the download takes its time. */
function pack(language, words, padding) {
  const files = {
    [`${language}.aff`]: "SET UTF-8\nTRY aábcčdďeéfghiíjklľmnňoóôprsštťuúvyýzž\nMAP 8\nMAP aáä\nMAP cč\nMAP eé\nMAP ií\nMAP lľ\nMAP sš\nMAP uú\nMAP zž\n",
    [`${language}.dic`]: `${words.length}\n${words.join("\n")}\n`,
    "LICENSE.txt": "Free to use.\n".padEnd(padding, "-"),
  };
  const about = { language, version: "1.0.0-1", licence: "MPL-2.0", source: SOURCE };
  const listed = Object.entries(files).map(([name, text]) => ({ name, bytes: Buffer.byteLength(text), sha256: sha256(text) }));
  const manifest = JSON.stringify({ format: 1, ...about, dictionaries: [{ rules: `${language}.aff`, words: `${language}.dic` }], files: listed });
  const offer = { ...about, bytes: listed.reduce((sum, { bytes }) => sum + bytes, 0), manifestSha256: sha256(manifest) };
  return { offer, files: Object.fromEntries(Object.entries({ ...files, "manifest.json": manifest }).map(([name, text]) => [`/${language}-1.0.0-1-${name}`, Buffer.from(text)])) };
}

const SLOVAK = "škola je miesto kde sa žiaci učia nové veci každý deň píšu poznámky do zošita a potom ich opakujú dôležité slovo učiteľka vysvetľuje látku na tabuli otázka odpoveď bunka základná jednotka života literatúra doma úloha".split(" ");
const ENGLISH = "line of a long note about the an invented part".split(" ");

/** The environment of a start that may fetch these dictionaries, and how the next answers go wrong. */
export async function dictionaries() {
  const packs = [pack("sk", SLOVAK, 3_700_000), pack("en", ENGLISH, 1_500_000)];
  const files = Object.assign({}, ...packs.map(({ files }) => files));
  const faults = new Set();
  const server = createServer(async ({ url }, response) => {
    const bytes = files[url];
    if (!bytes) return void response.writeHead(404).end();
    if (faults.delete(url)) return void response.end(Buffer.from(bytes).fill(0, 0, 1));
    // In pieces: the progress can be seen.
    for (let at = 0; at < bytes.length; at += 262_144) {
      response.write(bytes.subarray(at, at + 262_144));
      if (bytes.length > 262_144) await new Promise((done) => setTimeout(done, 150));
    }
    response.end();
  });
  await new Promise((done) => server.listen(0, "127.0.0.1", done));
  server.unref();
  const folder = mkdtempSync(join(tmpdir(), "tabula-dictionaries-"));
  writeFileSync(join(folder, "catalogue.json"), JSON.stringify({ format: 1, packs: packs.map(({ offer }) => offer) }));
  process.on("exit", () => rmSync(folder, { recursive: true, force: true }));
  return { env: { TABULA_DICTIONARIES: folder, TABULA_DICTIONARY_SITE: `http://127.0.0.1:${server.address().port}` }, faults };
}

const text = (value, mark) => ({ type: "text", text: value, ...(mark && { marks: [mark] }) });
const line = (...content) => ({ type: "paragraph", content: content.map((item) => (typeof item === "string" ? text(item) : item)) });
const cell = (type, value, background) => ({ type, attrs: { background: background ?? null }, content: [line(value)] });
const row = (type, ...cells) => ({ type: "tableRow", content: cells.map((value) => (typeof value === "string" ? cell(type, value) : cell(type, ...value))) });
const NOTE = {
  type: "doc",
  content: [
    line("Skola je miesto, kde sa žiaci učia nové veci."),
    line("Každý deň píšu ", text("poznamky", { type: "bold" }), " do zošita a potom ich opakujú."),
    { type: "callout", attrs: { kind: "definition" }, content: [line("Dolezite slovo: bunka je základná jednotka života.")] },
    { type: "table", content: [row("tableHeader", "Otázka", "Odpoveď"), row("tableCell", ["Ucitelka vysvetľuje látku", "yellow"], ["na tabuly", "purple"])] },
    { type: "codeBlock", content: [text("prnt nezmysl")] },
    line(text("odkazz", { type: "link", attrs: { href: "https://example.org/" } }), " www.odkazz.sk ", text("kodd", { type: "code" }), " doma úloha"),
  ],
};
const WRONG = ["Skola", "poznamky", "Dolezite", "Ucitelka", "tabuly"];

export const spell = ({ faults }) => async ({ js, size, sleep, press, visit, send }) => {
  mkdirSync(shots, { recursive: true });
  const shot = async (name) => writeFileSync(join(shots, `${name}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
  const until = async (what, say = what) => {
    for (let i = 0; !(await js(what)) && i < 100; i++) await sleep(100);
    assert(await js(what), say);
  };
  const theme = async (name) => (await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: name }] }), await sleep(300));
  const marked = () => js(`[...document.querySelectorAll(".ProseMirror .misspelt")].map((item) => item.textContent)`);
  const marks = async (expected, say) => {
    const now = JSON.stringify(expected);
    for (let i = 0; JSON.stringify(await marked()) !== now && i < 80; i++) await sleep(100);
    assert.deepEqual(await marked(), expected, say);
  };
  const textOf = (index) => js(`document.querySelectorAll(".ProseMirror p")[${index}].textContent`);
  const pack = (language) => `document.querySelector('[data-pack="${language}"]')`;
  const choose = (language, name) => js(`[...${pack(language)}.querySelectorAll("button")].find((b) => b.textContent.trim().startsWith("${name}")).click()`);
  const line = `document.querySelector("[data-spell]")`;
  const menu = `document.querySelector(":popover-open [role=menu]")`;
  const rows = () => js(`[...${menu}.querySelectorAll("[role^=menuitem]")].map((b) => b.querySelector(".grow").textContent.trim())`);
  const pick = (name) => js(`[...${menu}.querySelectorAll("[role^=menuitem]")].find((b) => b.querySelector(".grow").textContent.trim() === ${JSON.stringify(name)}).click()`);
  const mouse = async (word, button, shift = 0) => {
    const at = await js(`(() => { const box = [...document.querySelectorAll(".ProseMirror .misspelt")].find((m) => m.textContent === ${JSON.stringify(word)}).getBoundingClientRect(); return { x: box.left + box.width / 2 + ${shift}, y: box.top + box.height / 2 }; })()`);
    for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, ...at, button, buttons: button === "right" ? 2 : 1, clickCount: 1 });
    await sleep(150);
  };
  /** The menu, with its suggestions. */
  const arrived = () => until(`!!${menu} && !/Looking for/.test(${menu}.textContent)`, "the suggestions");

  await size(1180, 860);
  await theme("light");
  const page = `/page/${await makeNote(js, "Čo je škola", update("json", JSON.stringify(NOTE)), { spellLanguage: "sk" })}`;

  // Nothing installed: no marks, and one line that says why and leads to Settings.
  await visit(page);
  await until(`!!${line}`, "the line that says why");
  assert.match(await js(`${line}.textContent`), /Missing dictionary: Slovenčina\./);
  assert.deepEqual(await marked(), []);
  await shot("line-light");

  // Settings: fetched only after a click, with progress; cancelled, fetched again; damaged on the way, tried again.
  await js(`${line}.querySelector("a").click()`);
  await until(`!!${pack("sk")}`);
  assert.deepEqual(await js(`[location.pathname, ${pack("sk")}.dataset.state, ${pack("sk")}.querySelector("button:last-of-type").textContent.trim()]`), ["/settings/spelling", "offered", "where it comes from"]);
  assert.match(await js(`${pack("sk")}.textContent`), /Not installed, 4\sMB.*Download \(4\sMB\)/s);
  assert.match(await js(`document.querySelector("main").textContent`), /No dictionary yet: .*日本語/);
  await choose("sk", "Download");
  await until(`Number(${pack("sk")}.querySelector("[role=progressbar]")?.getAttribute("aria-valuenow")) > 20`, "progress");
  await shot("settings-downloading-light");
  await choose("sk", "Cancel");
  await until(`${pack("sk")}.dataset.state === "offered"`);
  await js(`${pack("sk")}.querySelector("button.button").focus()`);
  await choose("sk", "Download");
  faults.add("/en-1.0.0-1-en.dic");
  await choose("en", "Download");
  await until(`/arrived damaged/.test(${pack("en")}.textContent)`);
  await until(`${pack("sk")}.dataset.state === "ready"`);
  assert.equal(await js(`document.activeElement.textContent.trim()`), "Remove", "the button keeps the focus while it changes");
  await shot("settings-light");
  await theme("dark");
  await shot("settings-dark");
  await theme("light");
  await choose("en", "Try again");
  await until(`${pack("en")}.dataset.state === "ready"`);
  assert.match(await js(`document.querySelector("main [role=status]").textContent`), /English: Installed/);

  // The marks: in text, bold text, a callout and coloured cells; not in code, links and addresses. The note itself is as it was.
  await visit(page);
  await marks(WRONG, "marked");
  assert.equal(await js(`!!${line}`), false, "nothing to explain any more");
  assert.equal(await js(`document.querySelectorAll('.ProseMirror [aria-invalid="spelling"]').length`), WRONG.length, "a screen reader is told of each");
  assert.equal(await js(`document.querySelector("[data-saved]").dataset.saved`), "saved");
  await shot("marks-light");
  await theme("dark");
  await shot("marks-dark");
  await theme("light");

  // Right click: at once a menu at the word, then the right word in it. Choosing it is one step of undo.
  await mouse("poznamky", "right");
  assert(await js(`!!${menu}`), "the menu does not wait for suggestions");
  await arrived();
  const all = await rows();
  assert.equal(all[0], "poznámky");
  assert(all.indexOf("Add to dictionary") <= 5 && ["Ignore for now", "Turn into", "Make homework", "Delete"].every((name) => all.includes(name)), `rows: ${all}`);
  assert(await js(`(() => {
    const [word, box] = [[...document.querySelectorAll(".misspelt")].find((m) => m.textContent === "poznamky"), document.querySelector(":popover-open")].map((e) => e.getBoundingClientRect());
    return box.left >= word.right || box.right <= word.left || box.top >= word.bottom || box.bottom <= word.top;
  })()`), "the word stays in sight beside its menu");
  await shot("menu-light");
  await theme("dark");
  await shot("menu-dark");
  await theme("light");
  await pick("poznámky");
  await marks(WRONG.filter((word) => word !== "poznamky"));
  assert.match(await js(`document.querySelector(".ProseMirror strong").textContent`), /^poznámky$/, "its formatting stays");
  await press("z", 2, "KeyZ");
  await marks(WRONG, "undone in one step");
  assert.equal(await textOf(1), "Každý deň píšu poznamky do zošita a potom ich opakujú.");

  // Five suggestions that come late: the menu grows upwards, and the rows below stay where they were.
  const addTop = () => js(`[...${menu}.querySelectorAll("button")].find((b) => b.textContent.includes("Add to")).getBoundingClientRect().top`);
  await answerWith(js, "spell_suggest", { answer: { words: ["a", "b", "c", "d", "e"], states: ["checked"] } });
  await js(`(() => { const fake = window.fetch; window.slow = fake; window.fetch = (address, ...rest) => String(address).endsWith("/spell_suggest") ? new Promise((done) => setTimeout(done, 1500)).then(() => fake(address, ...rest)) : fake(address, ...rest); })()`);
  await mouse("poznamky", "right");
  const before = await addTop();
  await arrived();
  await sleep(200);
  assert(Math.abs((await addTop()) - before) < 1.5, `the rows below moved by ${(await addTop()) - before}`);
  await press("Escape");
  await js(`void (window.fetch = window.realFetch)`);

  // The same near the top and the bottom of the default window; in a low one the rows move, and a click that follows at once is ignored.
  const para = (value) => ({ type: "paragraph", content: [{ type: "text", text: value }] });
  const filler = Array.from({ length: 30 }, () => para("bunka"));
  const tall = `/page/${await makeNote(js, "Tall", update("json", JSON.stringify({ type: "doc", content: [...filler, para("poznamky"), ...filler] })), { spellLanguage: "sk" })}`;
  const FIVE = { answer: { words: ["a", "b", "c", "d", "e"], states: ["checked"] } };
  const late = async (height, block, isClicking) => {
    await size(1280, height);
    await visit(tall);
    // Only what is in view is marked: to the word first.
    await js(`[...document.querySelectorAll(".ProseMirror p")].find((p) => p.textContent === "poznamky").scrollIntoView({ block: "${block}" })`);
    await marks(["poznamky"]);
    await sleep(300);
    await answerWith(js, "spell_suggest", FIVE);
    // 1.5 s late.
    await js(`(() => { const fake = window.fetch; window.fetch = (address, ...rest) => String(address).endsWith("/spell_suggest") ? new Promise((done) => setTimeout(done, 1500)).then(() => fake(address, ...rest)) : fake(address, ...rest); })()`);
    await mouse("poznamky", "right");
    const before = await addTop();
    // Where a click follows at once: a pointer's click on "Add to dictionary" as soon as the rows have come.
    if (isClicking) {
      await js(`void (window.early = new Promise((done) => new MutationObserver((_, watch) => {
        const all = [...document.querySelectorAll(":popover-open [role=menuitem]")];
        if (!all.some((b) => b.textContent.trim() === "e")) return;
        watch.disconnect();
        setTimeout(() => { all.find((b) => b.textContent.includes("Add to")).dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 1 })); setTimeout(() => done(!!document.querySelector(":popover-open [role=menu]")), 50); });
      }).observe(document.body, { subtree: true, childList: true })))`);
      assert(await js("window.early"), "a click right after the rows moved is taken");
    } else await arrived();
    await sleep(200);
    const moved = Math.round((await addTop()) - before);
    await press("Escape");
    return moved;
  };
  for (const block of ["start", "end"]) {
    const moved = await late(800, block);
    console.log(`   word at the ${block} of 800 px: the rows moved by ${moved} px`);
    assert(Math.abs(moved) < 2, `the rows move: ${moved}`);
  }
  const low = await late(640, "start", true);
  console.log(`   640 px: the rows moved by ${low} px, and a click right after is ignored`);
  assert(low > 30, "a window of 640 px has no room: the click's check says nothing");
  await js(`void (window.fetch = window.realFetch)`);
  await answerWith(js, "spell_suggest");
  await size(1180, 860);
  await visit(page);
  await marks(WRONG);

  // One very long suggestion: cut, with its whole text in the tooltip, and no room is held for more.
  const long = "ž".repeat(80);
  await answerWith(js, "spell_suggest", { answer: { words: [long], states: ["checked"] } });
  await mouse("poznamky", "right");
  await arrived();
  assert.deepEqual(await js(`(() => {
    const first = ${menu}.querySelector("button"), add = [...${menu}.querySelectorAll("button")].find((b) => b.textContent.includes("Add to"));
    return [first.dataset.tip, ${menu}.scrollWidth - ${menu}.clientWidth, Math.round(add.getBoundingClientRect().top - first.getBoundingClientRect().top)];
  })()`), [long, 0, 33]);
  await press("Escape");
  await answerWith(js, "spell_suggest");

  // In a table it is the table's menu. Escape leaves everything as it is.
  await mouse("Ucitelka", "right");
  await arrived();
  assert((await rows()).includes("Merge cells"), `the rows of the table stay: ${await rows()}`);
  assert.equal((await rows())[0], "Učiteľka");
  await shot("menu-table-light");
  await press("Escape");
  assert.equal(await js(`!!${menu}`), false);

  // By keyboard: F7 at the word, the first suggestion has the focus, Enter takes it. The menu key does the same.
  await mouse("Skola", "left", 4);
  assert.deepEqual(await marked(), WRONG, "a caret in a marked word leaves the mark");
  await press("F7");
  await arrived();
  await until(`document.activeElement.textContent.trim() === "Škola"`, "the first suggestion has the focus");
  await press("Enter");
  await marks(WRONG.slice(1));
  assert.match(await textOf(0), /^Škola je/);
  // A word is marked only once it is left.
  await send("Input.insertText", { text: " zlle" });
  await sleep(1500);
  assert.deepEqual(await marked(), WRONG.slice(1), "still being written");
  await send("Input.insertText", { text: " " });
  await marks(["zlle", ...WRONG.slice(1)], "left");
  await press("F7");
  assert.equal(await js(`!!${menu}`), false, "no word at the caret, no menu");
  await press("ArrowLeft");
  await press("F7");
  assert(await js(`!!${menu}`), "at its end it is that word's");
  await press("Escape");
  for (let step = 0; step < 2; step++) await press("z", 2, "KeyZ"); // the space, the word
  await marks(WRONG.slice(1));

  // Add to dictionary, and Undo in the message; Ignore.
  await mouse("Dolezite", "left", 2);
  await js(`document.querySelector(".ProseMirror").dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }))`);
  await arrived();
  await pick("Add to dictionary");
  await marks(["poznamky", "Ucitelka", "tabuly"], "added");
  assert.match(await js(`document.querySelector(".toast").textContent`), /Word added to your dictionary/);
  await js(`document.querySelector(".toast button").click()`);
  await marks(WRONG.slice(1), "taken back");
  await mouse("Dolezite", "right");
  await arrived();
  await pick("Add to dictionary");
  await marks(["poznamky", "Ucitelka", "tabuly"]);
  await mouse("tabuly", "right");
  await arrived();
  await pick("Ignore for now");
  await marks(["poznamky", "Ucitelka"], "ignored");

  // Settings: the own word goes, the switch and the packs.
  await visit("/settings/spelling");
  await until(`document.querySelectorAll('[data-own="sk"] li').length === 1`);
  assert.equal(await js(`document.querySelector('[data-own="sk"] li span').textContent`), "Dolezite");
  await js(`document.querySelector('[data-own="sk"]').scrollIntoView({ block: "end" })`);
  await shot("settings-own-light");
  await js(`document.querySelector('[data-own="sk"] li button').click()`);
  await until(`!document.querySelector("[data-own]")`);
  await js(`document.querySelector("main [role=switch]").click()`);
  await until(`document.querySelector("main [role=switch]").getAttribute("aria-checked") === "false"`);
  await visit(page);
  await until(`/switched off/.test(${line}?.textContent)`);
  assert.deepEqual(await marked(), []);
  await js(`${line}.querySelector("button").click()`);
  await until(`!${line}`, "dismissed");
  await visit("/settings/spelling");
  await until(`!!${pack("sk")}`);
  await js(`document.querySelector("main [role=switch]").click()`);
  await until(`document.querySelector("main [role=switch]").getAttribute("aria-checked") === "true"`);
  await visit(page);
  const slovak = ["poznamky", "Dolezite", "Ucitelka"];
  await marks(slovak, "on again, and the removed word is marked");

  // The language of the note, in the panel: at once, for the marks and for a screen reader; Undo; a second one; none.
  const info = () => js(`[...document.querySelectorAll("aside [role=tab]")].find((b) => b.textContent === "Info").click()`).then(() => sleep(300));
  const field = (at) => `document.querySelectorAll("[data-languages] select")[${at}]`;
  const speak = (at, code) => js(`(() => { const field = ${field(at)}; field.value = "${code}"; field.dispatchEvent(new Event("change", { bubbles: true })); })()`);
  const spoken = () => js(`[...document.querySelectorAll("[data-languages] select")].map((field) => field.value).concat(document.querySelector(".ProseMirror").lang)`);
  await info();
  assert.deepEqual(await spoken(), ["sk", "", "sk"]);
  assert.deepEqual(await js(`["sk", "en", "cs", "none"].map((code) => ${field(0)}.querySelector(\`[value="\${code}"]\`).textContent)`), ["Slovenčina", "English", "Čeština (no dictionary)", "No spell-check"]);
  await shot("language-light");
  await theme("dark");
  await shot("language-dark");
  await theme("light");
  await speak(0, "en");
  await until(`document.querySelectorAll(".ProseMirror .misspelt").length > 15`, "Slovak words in an English note");
  assert.deepEqual(await spoken(), ["en", "", "en"]);
  assert.match(await js(`document.querySelector(".toast").textContent`), /Language of the note changed/);
  await js(`document.querySelector(".toast button").click()`);
  await marks(slovak, "undone");
  assert.deepEqual(await spoken(), ["sk", "", "sk"]);
  await speak(1, "en");
  await sleep(1000);
  await visit(page);
  await marks(slovak, "two languages, stored");
  await info();
  assert.deepEqual(await spoken(), ["sk", "en", "sk"]);
  await speak(1, "cs");
  await until(`/isn't available yet for: Čeština/.test(${line}?.textContent)`, "says which dictionary is missing");
  await marks([]);
  await speak(0, "none");
  await until(`!${line}`, "nothing to explain");
  assert.deepEqual([await marked(), await spoken()], [[], ["none", ""]]);
  // A word is added for the language that the note really has.
  await speak(0, "en");
  await until(`[...document.querySelectorAll(".misspelt")].some((m) => m.textContent === "zošita")`);
  await mouse("zošita", "right");
  await arrived();
  await pick("Add to dictionary");
  await until(`window.__TAURI_INTERNALS__.invoke("dictionary_words").then(({ words }) => words.some(({ word, language }) => word === "zošita" && language === "en"))`);
  await speak(0, "sk");
  await marks(slovak);
  await size(600, 860);
  await js(`document.querySelector('[data-toggle="inspector"]').click()`);
  await sleep(400);
  await info();
  await js(`document.querySelector("[data-languages]").scrollIntoView({ block: "center" })`);
  const fits = await js(`[...document.querySelectorAll("[data-languages] select")].every((field) => { const box = field.getBoundingClientRect(); return box.left >= 0 && box.right <= innerWidth; })`);
  assert(fits, "the row fits at 600");
  await shot("language-600-light");
  await theme("dark");
  await shot("language-600-dark");
  await theme("light");
  await size(1180, 860);
  await visit("/settings/spelling");
  await until(`!!${pack("sk")}`);
  await choose("sk", "Remove");
  await until(`${pack("sk")}.dataset.state === "offered"`);
  await visit(page);
  await until(`/Missing dictionary/.test(${line}?.textContent)`);
  assert.deepEqual(await marked(), []);

  if (process.env.SPELL_SPEED) await speed({ js, sleep, visit, send, until });
  console.log("ok spell");
};

/** `SPELL_SPEED=1`: from the key to the picture, in a note of 10,000 blocks, for docs/PERFORMANCE.md. Two words of each line are wrong. */
async function speed({ js, sleep, visit, send, until }) {
  const page = `/page/${await makeNote(js, "Long", update("long", 10_000), { spellLanguage: "en" })}`;
  await js(`window.__TAURI_INTERNALS__.invoke("spell_ignore", { word: "Line" })`);
  const all = { true: [], false: [] };
  /** Processor time of the page's own thread: how busy the computer is does not count. */
  const worked = { true: [], false: [] };
  await send("Performance.enable", { timeDomain: "threadTicks" });
  const taskTime = async () => (await send("Performance.getMetrics", {})).metrics.find(({ name }) => name === "TaskDuration").value * 1000;
  const strike = async (key) => {
    const event = { key, code: key === " " ? "Space" : `Key${key.toUpperCase()}`, windowsVirtualKeyCode: key === " " ? 32 : key.toUpperCase().charCodeAt(0) };
    await send("Input.dispatchKeyEvent", { type: "keyDown", ...event, text: key });
    await send("Input.dispatchKeyEvent", { type: "keyUp", ...event });
  };
  // In turns: the computer is not always equally busy.
  for (const isOn of [true, false, false, true, true, false, false, true]) {
    await js(`window.__TAURI_INTERNALS__.invoke("spell_turn", { isOn: ${isOn} }, { headers: { "Tabula-Call": crypto.randomUUID() } })`);
    await visit(page);
    await until(`document.querySelectorAll(".ProseMirror > *").length > 9000`);
    await js(`(() => {
      const line = document.querySelectorAll(".ProseMirror > p")[4000];
      line.scrollIntoView({ block: "center" });
      getSelection().collapse(line.firstChild, 4);
      document.querySelector(".ProseMirror").focus({ preventScroll: true });
      window.taken = [];
      document.addEventListener("keydown", (event) => requestAnimationFrame(() => {
        const channel = new MessageChannel();
        channel.port1.onmessage = () => taken.push(performance.now() - event.timeStamp);
        channel.port2.postMessage(0);
      }), true);
    })()`);
    if (isOn) await until(`document.querySelectorAll(".misspelt").length > 10`);
    await sleep(1500);
    // Quick ones, and every fifth after a pause of 0.3 to 1.5 s, which is when the words are looked at.
    for (let i = 0; i < 150; i++) {
      await strike(i % 7 === 6 ? " " : "abcdefg"[i % 7]);
      await sleep(i % 5 === 4 ? 300 + ((i * 37) % 1200) : 90);
    }
    await sleep(2000);
    all[isOn].push(...(await js("taken")));
    const before = await taskTime();
    for (let i = 0; i < 40; i++) await strike("x").then(() => sleep(150));
    worked[isOn].push(((await taskTime()) - before) / 40);
  }
  for (const [isOn, taken] of Object.entries(all)) {
    taken.sort((a, b) => a - b);
    const at = (part) => taken[Math.floor(taken.length * part)].toFixed(1);
    console.log(`   spell-check on: ${isOn}, ${taken.length} keys, p50 ${at(0.5)} ms, p95 ${at(0.95)} ms, worst ${taken.at(-1).toFixed(1)} ms; work for one key ${worked[isOn].map((ms) => ms.toFixed(1)).join(", ")} ms`);
  }
}
