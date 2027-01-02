// Added by the review of the backlinks: "Linked from" with many linking pages, by keyboard, at both widths, and what its
// five seconds do. Run alone: node tests/render-check.mjs backlinksReview
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { makeNote, update } from "./notes-in-app.mjs";

const line = (...content) => ({ type: "paragraph", content });
const text = (value) => ({ type: "text", text: value });

export async function backlinksReview({ js, size, visit, send, press, sleep }) {
  const pictures = join(import.meta.dirname, "../../../.work/backlinks-shots/review");
  mkdirSync(pictures, { recursive: true });
  const failed = [];
  const check = (is, what) => {
    console.log(`${is ? "ok  " : "FAIL"} ${what}`);
    if (!is) failed.push(what);
  };
  const shot = async (name) => writeFileSync(join(pictures, `${name}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
  const target = await makeNote(js, "Vectors", "");
  const chip = { type: "pageChip", attrs: { pageId: target } };
  const note = (content) => update("json", JSON.stringify({ type: "doc", content }));
  const subjects = await js(`window.__TAURI_INTERNALS__.invoke("library").then(({ subjects }) => subjects.map(({ subject }) => subject.id))`);
  const plain = note([line(text("See also "), chip, text(" for the sum of two vectors."))]);
  for (let n = 1; n <= 22; n++) await makeNote(js, `Page ${n}`, plain, n % 2 ? { subjectId: subjects[n % subjects.length] } : {});
  const markup = `<img src=x onerror="window.broken=1"><b>bold</b> ${"x".repeat(400)}`;
  await makeNote(js, `<b>Title</b> ${"wide".repeat(40)}`, note([line(text(markup), chip, chip, chip)]), { subjectId: subjects[0] });
  const inside = {
    Cell: [{ type: "table", content: [{ type: "tableRow", content: [{ type: "tableCell", content: [line(text("in a cell "), chip)] }] }] }],
    Callout: [{ type: "callout", content: [line(text("in a callout "), chip, text(" and a sentence that is long enough to need more than the two lines that a row has for it, because students write long sentences in their notes now and then."))] }],
    Toggle: [{ type: "details", content: [{ type: "detailsSummary", content: [text("in a toggle "), chip] }, { type: "detailsContent", content: [line(text("body"))] }] }],
    Cue: [{ type: "cueBlock", content: [{ type: "cuePrompt", content: [text("in a cue "), chip] }, { type: "cueNotes", content: [line(text("body"))] }] }],
    Card: [line(text("how this page begins")), { type: "documentBlock", attrs: { pageId: target } }],
  };
  for (const [title, content] of Object.entries(inside)) await makeNote(js, title, note(content));
  const made = Date.now();
  await size(1440, 900);
  await visit(`/page/${target}`);
  const info = `[...document.querySelectorAll("[role=tab]")].find((tab) => /^Info/.test(tab.textContent)).click()`;
  await js(info);
  const count = () => js(`document.querySelectorAll("[data-backlink]").length`);
  const all = `[...document.querySelectorAll("[role=tabpanel] button")].find((button) => /\\(28\\)/.test(button.textContent))`;
  for (let i = 0; !(await js(`!!${all}`)) && i < 600; i++) await sleep(100);
  check(await js(`!!${all}`), `28 linking pages are found (${Date.now() - made} ms after the last one was written)`);
  check((await count()) === 20, "20 rows at first");

  // By keyboard.
  await js(`[...document.querySelectorAll("[data-backlink]")].at(-1).focus()`);
  await press("Tab");
  check(await js(`document.activeElement === ${all}`), "Tab goes from the last row to Show all");
  await press("Enter");
  check((await count()) === 28, "Show all shows the rest");
  const after = await js(`document.activeElement === document.body ? "nothing" : document.activeElement.outerHTML.slice(0, 120)`);
  check(after !== "nothing", `the focus after Show all is on: ${after}`);

  const hostile = await js(`[...document.querySelectorAll("[data-backlink]")].find((row) => row.textContent.includes("<b>Title")).innerHTML`);
  check(!/<img|<b>/.test(hostile) && !(await js("window.broken")), "markup is shown as text");
  console.log(await js(`[...document.querySelectorAll("[data-backlink]")].map((row) => row.innerText.replaceAll("\\n", " | ").slice(0, 90)).join("\\n")`));
  const lines = await js(`(() => { const box = [...document.querySelectorAll("[data-backlink] .around")].find((item) => item.textContent.startsWith("in a callout")); const style = getComputedStyle(box); return [style.display, Math.round(box.clientHeight / (parseFloat(style.lineHeight) || 1.5 * parseFloat(style.fontSize)))]; })()`);
  check(lines[1] <= 2, `the text around a link takes two lines at most: ${lines}`);
  const sideways = `Math.max(document.documentElement.scrollWidth - innerWidth, ...[...document.querySelectorAll("aside, aside > div")].map((e) => e.scrollWidth - e.clientWidth))`;
  check((await js(sideways)) <= 0, "nothing scrolls sideways at 1440");

  // What the five seconds do.
  await js(`(() => {
    const real = window.fetch;
    window.asked = [];
    window.fetch = (input, init) => (asked.push(String(input.url ?? input).split("/").at(-1)), real(input, init));
    document.querySelectorAll("[data-backlink]")[10].focus();
    const panel = document.querySelector("[role=tabpanel]");
    window.changes = 0;
    new MutationObserver((list) => (window.changes += list.length)).observe(panel, { childList: true, subtree: true, characterData: true, attributes: true });
    let at = panel;
    while (at && at.scrollHeight <= at.clientHeight) at = at.parentElement;
    window.scroller = at;
    if (at) at.scrollTop = 300;
    window.was = [document.activeElement, at?.scrollTop];
  })()`);
  await sleep(11_500);
  check(await js("document.activeElement === was[0] && scroller?.scrollTop === was[1]"), `focus and scroll stay through two refreshes (scroll ${await js("was[1]")})`);
  check((await js("changes")) === 0, `nothing is drawn again: ${await js("changes")} changes`);
  const asks = async () => (await js("asked.splice(0)")).filter((name) => name === "page_backlinks").length;
  check((await asks()) >= 2, "it asks every five seconds while it is shown");
  await js(`[...document.querySelectorAll("[role=tab]")][0].click()`);
  await sleep(500);
  await asks();
  await sleep(11_000);
  check((await asks()) === 0, "it asks for nothing while another tab is shown");
  // Another tab and back: is the list there at once?
  await js(`window.empty = 0; ${info}`);
  await sleep(40);
  console.log(`40 ms after coming back to the tab: ${await count()} rows`);
  await sleep(600);

  for (const [name, width, scheme, locale] of [["en-1440-light", 1440, "light", "en"], ["en-1440-dark", 1440, "dark", "en"], ["sk-1440-light", 1440, "light", "sk"], ["sk-600-dark", 600, "dark", "sk"], ["sk-600-light", 600, "light", "sk"], ["en-600-light", 600, "light", "en"]]) {
    await js(`localStorage.setItem("locale", "${locale}")`);
    await size(width, 900);
    await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
    await visit(`/page/${target}`);
    if (!(await js(`!!document.querySelector("[role=tab]")`))) await js(`document.querySelector('[data-toggle="inspector"]').click()`);
    await sleep(700);
    await js(info);
    await sleep(900);
    await js(`document.querySelector("[data-backlink]")?.scrollIntoView({ block: "center" })`);
    await sleep(300);
    await shot(name);
    check((await js(sideways)) <= 0 && (await count()) === 20, `${name}: fits, 20 rows`);
    await js(`[...document.querySelectorAll("[data-backlink]")].at(-1)?.scrollIntoView({ block: "center" })`);
    await sleep(200);
    await shot(`${name}-end`);
  }
  await send("Emulation.setEmulatedMedia", { features: [] });
  // The empty sentence in Slovak.
  const lonely = await makeNote(js, "Alone", "");
  await js(`localStorage.setItem("locale", "sk")`);
  await size(1440, 900);
  await visit(`/page/${lonely}`);
  await js(info);
  await sleep(900);
  await shot("sk-empty");
  console.log(await js(`[...document.querySelectorAll("[role=tabpanel] p")].map((p) => p.textContent).join(" | ")`));

  // What a screen reader gets, in English.
  await js(`localStorage.setItem("locale", "en")`);
  await visit(`/page/${target}`);
  await js(info);
  await sleep(1200);
  await send("Accessibility.enable");
  const { nodes } = await send("Accessibility.getFullAXTree");
  for (const node of nodes.filter((node) => node.role?.value === "link" && /See also|how this|in a|bold/.test(node.name?.value ?? "")).slice(0, 8)) console.log(`link "${node.name.value.slice(0, 160)}"`);
  await send("Accessibility.disable");

  // Opening one, and coming back.
  await js(`document.querySelectorAll("[data-backlink]")[2].focus()`);
  await press("Enter");
  await sleep(900);
  const where = () => js(`location.pathname + " focus: " + document.activeElement.tagName + " tab: " + document.querySelector("[role=tab][aria-selected=true]")?.textContent`);
  console.log(`opened ${await where()}`);
  check((await js("location.pathname")) !== `/page/${target}`, "Enter opens the page");
  await js("history.back()");
  await sleep(900);
  console.log(`back ${await where()}`);

  // A note that is open and being written into.
  const open = await makeNote(js, "Being written", "");
  const began = Date.now();
  await js(`(async () => {
    const { invoke } = window.__TAURI_INTERNALS__;
    const { session } = await invoke("open_note", { id: "${open}" });
    window.session = session;
    await invoke("write_note", { session, first: 0, operations: [{ id: crypto.randomUUID(), update: ${JSON.stringify(plain)}, isEdit: true }] });
  })()`);
  const isListed = `window.__TAURI_INTERNALS__.invoke("page_backlinks", { id: "${target}" }).then(({ pages }) => pages.some(({ page }) => page.id === "${open}"))`;
  for (let i = 0; !(await js(isListed)) && i < 300; i++) await sleep(100);
  check(await js(isListed), `a link in a note that stays open is listed after ${Date.now() - began} ms`);
  await js(`window.__TAURI_INTERNALS__.invoke("close_note", { session })`);

  // Purged: a page that was linked to, then one that links.
  await js(`(async () => { const { invoke } = window.__TAURI_INTERNALS__; for (const id of ["${open}"]) { await invoke("delete_page", { id }); await invoke("purge_page", { id, confirmed: [] }); } })()`);
  check(!(await js(isListed)), "a purged page is not listed");
  for (const id of ["x", "' OR 1=1 --", "11111111-2222-4333-8444-555555555555"]) console.log(`asked for ${id}: ${await js(`window.__TAURI_INTERNALS__.invoke("page_backlinks", { id: ${JSON.stringify(id)} }).then(JSON.stringify, JSON.stringify)`)}`);
  assert.deepEqual(failed, []);
  console.log("ok the review of the backlinks");
}
