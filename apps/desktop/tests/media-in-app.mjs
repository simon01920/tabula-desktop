// Pictures and files in a note, in the running app: put in by a real drop through the real commands, shown through `tabula-file:`.
// Every file is made here, in the page. Nothing is ever opened outside: a test run has no desktop, and `open_file` is answered here.
import assert from "node:assert/strict";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { answerWith, makeNote } from "./notes-in-app.mjs";

const shots = join(import.meta.dirname, "../../../.work/media-shots");

/** Two seconds of flat shapes, made with ffmpeg's `color` and `drawbox` sources. */
const CLIP = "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";

/** In the page: `files.picture()` and its like, and `drop(files)` on the note's sheet. */
export const inPage = `(() => {
  const canvas = (width, height, hue) => {
    const node = document.createElement("canvas");
    [node.width, node.height] = [width, height];
    const draw = node.getContext("2d");
    draw.fillStyle = "hsl(" + hue + " 45% 22%)";
    draw.fillRect(0, 0, width, height);
    draw.fillStyle = "hsl(" + hue + " 55% 55%)";
    draw.beginPath();
    draw.ellipse(width / 2, height / 2, width * 0.4, height * 0.38, 0, 0, 7);
    draw.fill();
    draw.fillStyle = "hsl(" + hue + " 60% 30%)";
    for (let i = 0; i < 12; i++) draw.fillRect(width * (0.24 + (i % 4) * 0.14), height * (0.3 + Math.floor(i / 4) * 0.15), width * 0.09, height * 0.1);
    return node;
  };
  const picture = async (name, width, height, hue) => new File([await new Promise((done) => canvas(width, height, hue).toBlob(done))], name, { type: "image/png" });
  const sound = (name) => {
    const rate = 8000, data = new Uint8Array(44 + rate * 4);
    const view = new DataView(data.buffer);
    const text = (at, word) => [...word].forEach((letter, i) => view.setUint8(at + i, letter.charCodeAt(0)));
    text(0, "RIFF"); view.setUint32(4, data.length - 8, true); text(8, "WAVE"); text(12, "fmt "); view.setUint32(16, 16, true); view.setUint16(20, 1, true); view.setUint16(22, 1, true);
    view.setUint32(24, rate, true); view.setUint32(28, rate, true); view.setUint16(32, 1, true); view.setUint16(34, 8, true); text(36, "data"); view.setUint32(40, rate * 4, true);
    data.fill(128, 44);
    return new File([data], name, { type: "audio/wav" });
  };
  const video = async (name) => new File([Uint8Array.from(atob("${CLIP}"), (letter) => letter.charCodeAt(0))], name, { type: "video/webm" });
  const plain = (name, size, start = "%PDF-1.4 ") => {
    const data = new Uint8Array(size);
    new TextEncoder().encodeInto(start, data);
    return new File([data], name);
  };
  const drop = (files, type = "drop") => {
    const data = new DataTransfer();
    files.forEach((file) => data.items.add(file));
    const blocks = document.querySelector(".ProseMirror");
    const box = blocks.lastElementChild.getBoundingClientRect();
    blocks.lastElementChild.dispatchEvent(new DragEvent(type, { dataTransfer: data, bubbles: true, cancelable: true, clientX: box.left + 60, clientY: box.bottom - 2 }));
  };
  const watch = (ms) => new Promise((done) => {
    const seen = [], start = performance.now();
    (function tick() {
      const frames = [...document.querySelectorAll(".ProseMirror .frame")];
      const host = document.querySelector(".ProseMirror")?.parentElement;
      if (frames.length && host.style.opacity !== "0") {
        const moving = frames[0].getAnimations().find((item) => item.effect.getTiming().duration === 500);
        seen.push({ at: Math.round(performance.now() - start), heights: frames.map((frame) => frame.offsetHeight).join(), isBlock: !!frames[0].closest(".media"), moved: moving ? Math.round(moving.currentTime) : null });
      }
      if (performance.now() - start < ms) requestAnimationFrame(tick);
      else done(seen);
    })();
  });
  window.media = { picture, sound, video, plain, drop, watch };
})()`;

export async function media({ js, size, send, sleep, press, visit }) {
  mkdirSync(shots, { recursive: true });
  const until = async (what, say = what) => {
    for (let i = 0; !(await js(what)) && i < 100; i++) await sleep(100);
    if (await js(what)) return;
    const { data } = await send("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(shots, "failed.png"), Buffer.from(data, "base64"));
    assert.fail(say + "\n" + (await js(`[...document.querySelectorAll(".ProseMirror > *, .toast")].map((node) => node.className + " | " + node.innerText.replaceAll("\\n", " / ") + " | " + [...node.querySelectorAll("img, video, audio")].map((item) => item.tagName + " " + item.getAttribute("src") + " " + (item.naturalWidth ?? item.videoWidth ?? item.duration) + " " + item.error?.message).join()).join("\\n")`)));
  };
  const dark = (on) => send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: on ? "dark" : "light" }] });
  /** In both themes. */
  const both = async (name, show) => {
    for (const theme of ["light", "dark"]) {
      await dark(theme === "dark");
      if (show) await js(`document.querySelector(${JSON.stringify(show)}).scrollIntoView({ block: "center" })`);
      await sleep(350);
      const { data } = await send("Page.captureScreenshot", { format: "png" });
      writeFileSync(join(shots, `${name}-${theme}.png`), Buffer.from(data, "base64"));
    }
    await dark(false);
  };
  const invoke = (command, args) => js(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(command)}, ${JSON.stringify(args)})`);
  await size(1440, 900);
  const note = await makeNote(js, "Fotosyntéza", "");
  const other = await makeNote(js, "Iná poznámka", "");
  const caretAtEnd = `(() => { const text = document.querySelector(".ProseMirror"); text.focus(); const range = document.createRange(); range.selectNodeContents(text.lastElementChild); range.collapse(false); getSelection().removeAllRanges(); getSelection().addRange(range); })()`;
  const open = async (id) => {
    await visit(`/page/${id}`);
    await until(`!!document.querySelector(".ProseMirror")`);
    await js(inPage);
    await js(caretAtEnd);
    await sleep(200);
  };
  // While a dropped picture lands it lies on top of the text that moves out of its way (C1).
  await open(await makeNote(js, "Pristátie", ""));
  await dark(false);
  await js(`document.querySelector(".ProseMirror").editor.commands.setContent(Array.from({ length: 8 }, (_, i) => "<p>Riadok " + i + ": text pod obrázkom, ktorý sa posúva a nesmie ho prekryť.</p>").join(""))`);
  await sleep(300);
  await js(`media.picture("pristatie.png", 1600, 900, 200).then((file) => { const line = document.querySelector(".ProseMirror p"), box = line.getBoundingClientRect(), data = new DataTransfer(); data.items.add(file); line.dispatchEvent(new DragEvent("drop", { dataTransfer: data, bubbles: true, cancelable: true, clientX: box.left + 200, clientY: box.bottom - 2 })); })`);
  // The block, not the placeholder; then everything is held still.
  await js(`new Promise((done) => (function look() { const frame = document.querySelector(".ProseMirror .media .frame"); if (!frame?.getAnimations().length) return requestAnimationFrame(look); window.held = document.querySelector(".ProseMirror").getAnimations({ subtree: true }); held.forEach((item) => item.pause()); done(); })())`);
  const frames = [];
  for (const time of [60, 140]) {
    frames.push(await js(`(() => { held.forEach((item) => (item.currentTime = ${time})); const frame = document.querySelector(".ProseMirror .media .frame"), box = frame.getBoundingClientRect(); return { onTop: Array.from({ length: 81 }, (_, i) => document.elementFromPoint(box.left + (box.width * (1 + (i % 9))) / 10, box.top + (box.height * (1 + Math.floor(i / 9))) / 10)).every((hit) => frame.contains(hit)), opacity: Number(getComputedStyle(frame).opacity) }; })()`));
    writeFileSync(join(shots, `landing-${time}.png`), Buffer.from((await send("Page.captureScreenshot", { format: "png" })).data, "base64"));
  }
  assert(frames.every((frame) => frame.onTop && frame.opacity >= 0.92), "the landing picture is on top: " + JSON.stringify(frames));
  await js(`held.forEach((item) => item.finish())`);
  await sleep(100);
  assert.equal(await js(`document.querySelectorAll(".ProseMirror .aloft").length`), 0, "and lies down again");

  await open(note);

  // The drop line, then the drop.
  await js(`media.picture("chloroplast.png", 1600, 900, 120).then((file) => media.drop((window.first = [file]), "dragover"))`);
  await until(`document.querySelector(".dropline").matches(":popover-open") && document.querySelector(".paper").classList.contains("dropping")`, "the drop line");
  assert.equal(await js(`document.querySelector(".dropline span").textContent`), "Picture lands here");
  await both("drop-line");
  // B3, B4: the movement is seen, on the block too, and the place has one height from its first frame.
  const landing = await js(`(() => { const seen = media.watch(1200); media.drop(window.first); return seen; })()`);
  assert.equal(new Set(landing.map((frame) => frame.heights)).size, 1, "one height: " + JSON.stringify([...new Set(landing.map((frame) => frame.heights))]));
  const onBlock = landing.filter((frame) => frame.isBlock && frame.moved !== null);
  assert(onBlock.length > 5 && Math.max(...onBlock.map((frame) => frame.moved)) > 380, "the block lands: " + JSON.stringify(landing.slice(0, 12)));
  await until(`document.querySelector(".ProseMirror .media img")?.naturalWidth === 1600`, "the picture is shown through tabula-file");
  assert.match(await js(`document.querySelector(".ProseMirror .media img").src`), /tabula-file/);
  assert.equal(await js(`document.querySelectorAll(".dropline:popover-open, .paper.dropping").length`), 0);

  // A tall picture gets the width that makes it 640 high.
  await js(caretAtEnd);
  await js(`media.picture("list.png", 1200, 1600, 80).then((file) => media.drop([file]))`);
  await until(`document.querySelectorAll(".ProseMirror .media img").length === 2 && [...document.querySelectorAll(".ProseMirror .media img")].every((image) => image.naturalWidth)`);
  assert.equal(await js(`Math.round(document.querySelectorAll(".ProseMirror .media .frame")[1].offsetHeight / 10)`), 64);

  // A note that is opened shows every picture in its size from the first time it is seen.
  const goTo = (id) => js(`(() => { const link = document.body.appendChild(document.createElement("a")); link.href = "/page/${id}"; link.click(); link.remove(); })()`);
  await goTo(other);
  await until(`location.pathname.endsWith("${other}") && !document.querySelector(".ProseMirror .media")`, "the other note");
  await js(inPage);
  const opening = await js(`(() => { const seen = media.watch(1500); const link = document.body.appendChild(document.createElement("a")); link.href = "/page/${note}"; link.click(); link.remove(); return seen; })()`);
  assert(opening.length && new Set(opening.map((frame) => frame.heights)).size === 1, "one height on opening: " + JSON.stringify([...new Set(opening.map((frame) => frame.heights))]));
  await sleep(700);
  await js(inPage);

  // B1: left while the second file is still copied; the finished one is in the note.
  await goTo(other);
  await until(`location.pathname.endsWith("${other}") && !document.querySelector(".ProseMirror .media")`);
  await sleep(700);
  await js(inPage);
  await js(caretAtEnd);
  await js(`media.drop([media.plain("hotový.pdf", 2000), media.plain("veľký.bin", 80 * 1048576, "x")])`);
  await until(`!!document.querySelector(".ProseMirror .media .fcard") && !!document.querySelector(".pending")`, "the first is in while the second is copied");
  await goTo(note);
  await until(`location.pathname.endsWith("${note}")`);
  await sleep(700);
  await goTo(other);
  await until(`location.pathname.endsWith("${other}") && document.querySelector(".ProseMirror .media .name")?.textContent === "hotový.pdf"`, "the finished file stayed in its note");
  await js(`document.querySelector(".ProseMirror").editor.commands.clearContent(true)`);
  await sleep(700);
  await goTo(note);
  await until(`location.pathname.endsWith("${note}") && document.querySelectorAll(".ProseMirror .media img").length === 2`);
  await sleep(700);
  await js(inPage);
  await js(caretAtEnd);

  // Files of every kind, and two that are refused.
  await js(caretAtEnd);
  await js(`media.video("pokus.webm").then((video) => media.drop([video, media.plain("Pracovný list 4.pdf", 2400000), media.plain("merania-B.zip", 14000, "PK\\u0003\\u0004"), media.sound("výklad.wav"), media.plain("prázdny.txt", 0), media.plain("panoráma.svg", 11 * 1048576, "<svg xmlns='http://www.w3.org/2000/svg' width='10' height='10'>")]))`);
  await until(`!!document.querySelector(".ProseMirror .video") && !!document.querySelector(".pending .refused")`);
  // A player loads once it is near what is seen.
  await js(`document.querySelector(".ProseMirror .video").scrollIntoView({ block: "center" })`);
  await until(`!!document.querySelector(".ProseMirror .video video")?.videoWidth && document.querySelectorAll(".ProseMirror .media .fcard").length === 4 && !!document.querySelector(".pending .refused")`, "video, cards, sound and the refusal");
  assert.deepEqual(await js(`[document.querySelector(".pending .refused .line").textContent, !!document.querySelector(".ProseMirror .media audio")?.duration, document.querySelector(".ProseMirror .media .under")?.textContent.includes("Too large")]`), ["This file is empty, so there is nothing to keep.", true, true]);
  await both("file-cards", ".ProseMirror .media .fcard");
  await both("video", ".ProseMirror .video");
  await both("states-refused", ".pending .refused");

  // A picture is selected by a click: bar and handles. Size, handle by keyboard, description, caption, undo.
  const first = `document.querySelector(".ProseMirror .media .frame")`;
  await js(`${first}.scrollIntoView({ block: "center" })`);
  const click = async (expression, count = 1) => {
    await js(`(${expression}).scrollIntoView({ block: "center" })`);
    await sleep(300);
    const { x, y } = await js(`(() => { const box = (${expression}).getBoundingClientRect(); return { x: box.left + box.width / 2, y: box.top + box.height / 2 }; })()`);
    for (let clickCount = 1; clickCount <= count; clickCount++) for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount });
    await sleep(300);
  };
  await click(first);
  await until(`!!document.querySelector(".picture-bar:popover-open") && !!document.querySelector(".ProseMirror-selectednode .grip")`, "the bar and the handle");
  await both("picture-selected");
  // The bar is away while the width is dragged.
  const grip = await js(`(() => { const box = document.querySelector(".ProseMirror-selectednode .grip").getBoundingClientRect(); return { x: box.left + box.width / 2, y: box.top + box.height / 2 }; })()`);
  const mouse = (type, x) => send("Input.dispatchMouseEvent", { type, x, y: grip.y, button: "left", buttons: 1, clickCount: 1 });
  await mouse("mousePressed", grip.x);
  await mouse("mouseMoved", grip.x - 120);
  await sleep(200);
  assert.equal(await js(`getComputedStyle(document.querySelector(".picture-bar")).visibility`), "hidden", "no bar over the guides");
  await both("resizing");
  await mouse("mouseReleased", grip.x - 120);
  await sleep(300);
  await js(`document.querySelector(".ProseMirror-selectednode .grip").focus()`);
  await press("ArrowLeft", 8);
  const widthOf = () => js(`${first}.style.width`);
  assert.match(await widthOf(), /^\d+%$/);
  await js(`[...document.querySelector(".picture-bar").querySelectorAll("button")].find((button) => button.getAttribute("aria-label")?.startsWith("Size")).click()`);
  await sleep(300);
  await both("size-menu");
  const resize = await js(`(() => { [...document.querySelectorAll("[role=menuitemradio]")].find((item) => item.textContent.startsWith("Half")).click(); return ${first}.getAnimations().map((item) => item.effect.getTiming().duration); })()`);
  assert(resize.includes(200), "a size from the menu moves: " + resize);
  await sleep(300);
  assert.equal(await widthOf(), "50%");
  await click(first);
  // B6: measured from before the field opens.
  const below = `document.querySelectorAll(".ProseMirror .media")[1].getBoundingClientRect().top`;
  const before = await js(below);
  await js(`[...document.querySelectorAll(".picture-bar button")].find((button) => button.textContent.trim() === "Caption").click()`);
  await sleep(300);
  assert.equal(await js(below), before, "opening the field does not move the text");
  assert(await js(`document.querySelector("input.caption-field").getBoundingClientRect().bottom <= ${first}.getBoundingClientRect().bottom`), "and the field covers no line");
  await both("caption-field");
  await send("Input.insertText", { text: "Chloroplast so stĺpcami tylakoidov" });
  assert.equal(await js(below), before, "the field does not move the text");
  await press("Enter");
  await until(`document.querySelector(".ProseMirror figcaption")?.textContent.includes("tylakoidov")`, "the caption");
  await press(" ", 0, "Space");
  await until(`!!document.querySelector("dialog.larger[open]") && document.activeElement.getAttribute("aria-label") === "Close"`, "larger, with the focus on Close");
  await both("larger");
  await press("Escape");
  await until(`!document.querySelector("dialog.larger") && !!document.querySelector(".ProseMirror-selectednode")`, "closed, and the picture has the focus again");
  await press("z", 2, "KeyZ");
  await until(`!document.querySelector(".ProseMirror figcaption")`, "undo takes the caption");
  await press("y", 2, "KeyY");
  await until(`!!document.querySelector(".ProseMirror figcaption")`, "redo puts it back");

  // B5: started with the large button, the bar goes when the pointer has left.
  await js(`document.querySelector(".ProseMirror .video").scrollIntoView({ block: "center" })`);
  await js(`document.querySelector(".ProseMirror .video video").loop = true`);
  await click(`document.querySelector(".ProseMirror .video .bigplay")`);
  await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 5, y: 5 });
  await sleep(2700);
  assert.equal(await js(`getComputedStyle(document.querySelector(".ProseMirror .video .controls")).opacity`), "0", "the controls of a playing video go");
  await js(`document.querySelector(".ProseMirror .video video").pause()`);

  // Enter on a file card opens it, by the app's own command; here that is only answered.
  await answerWith(js, "open_file", { answer: { status: "refused", reason: "notOpenable" } });
  await click(`[...document.querySelectorAll(".ProseMirror .media .fcard .sheet")][0]`);
  await press("Enter");
  await until(`document.querySelector(".toast .text")?.textContent === "Update Tabula to open this."`, "open_file was asked");
  await answerWith(js, "open_file");
  await js(`[...document.querySelectorAll(".ProseMirror-selectednode .menu-holder > button")][0].click()`);
  await sleep(300);
  await both("file-menu");
  await press("Escape");

  // Copied into another note: that page gets its own record first.
  const ids = await js(`(async () => {
    const text = document.querySelector(".ProseMirror");
    text.focus();
    text.editor.commands.selectAll();
    const data = new DataTransfer();
    text.dispatchEvent(new ClipboardEvent("copy", { clipboardData: data, bubbles: true, cancelable: true }));
    window.copied = { html: data.getData("text/html"), text: data.getData("text/plain") };
    const ids = [];
    text.editor.state.doc.descendants((node) => { if (node.attrs.attachmentId) ids.push(node.attrs.attachmentId); });
    return ids;
  })()`);
  const copied = await js(`window.copied`);
  // By the app's own router: what was copied is kept only as long as the window.
  await js(`(() => { const link = document.body.appendChild(document.createElement("a")); link.href = "/page/${other}"; link.click(); link.remove(); })()`);
  await until(`location.pathname.endsWith("${other}") && !document.querySelector(".ProseMirror .media") && !!document.querySelector(".ProseMirror")`, "the other note");
  await sleep(700);
  await js(inPage);
  await js(caretAtEnd);
  await js(`(() => { const data = new DataTransfer(); data.setData("text/html", ${JSON.stringify(copied.html)}); data.setData("text/plain", ${JSON.stringify(copied.text)}); document.querySelector(".ProseMirror").dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true })); })()`);
  await until(`document.querySelectorAll(".ProseMirror .media").length === ${ids.length}`, "the blocks are pasted");
  await sleep(1000);
  const pasted = await js(`(() => { const ids = []; document.querySelector(".ProseMirror").editor.state.doc.descendants((node) => { if (node.attrs.attachmentId) ids.push(node.attrs.attachmentId); }); return ids; })()`);
  assert(pasted.length === ids.length && pasted.every((id) => !ids.includes(id)), "every pasted block names this page's own record");
  assert((await invoke("page_files", { pageId: other, ids: pasted })).every(Boolean));

  // A file that is not here keeps its place.
  // Each block is told that its own file is missing, whichever it asks about.
  await js(`(() => {
    const real = (window.realFetch ??= window.fetch);
    window.fetch = (address, init) => {
      const command = decodeURIComponent(String(address).split("/").at(-1));
      if (command !== "copy_files" && command !== "page_files") return real(address, init);
      const { ids } = JSON.parse(init.body);
      const files = ids.map((id) => ({ id, fileName: "chloroplast.png", byteCount: 1000, mimeType: "image/png", show: "picture", pixelWidth: 1600, pixelHeight: 900, isMissing: true, hasNewVersion: false }));
      return Promise.resolve(new Response(JSON.stringify(command === "page_files" ? files : { status: "copied", files }), { headers: { "content-type": "application/json", "Tauri-Response": "ok" } }));
    };
  })()`);
  await js(`window.dispatchEvent(new Event("focus"))`);
  await until(`!!document.querySelector(".ProseMirror .frame.waiting")`, "waiting for sync");
  await both("states-waiting", ".ProseMirror .frame.waiting");
  await js(`window.fetch = window.realFetch`);

  // Discard asks first, by name.
  await js(`(() => {
    const real = window.realFetch;
    window.fetch = async (address, init) => {
      const answer = await real(address, init);
      if (!String(address).endsWith("copy_files")) return answer;
      const body = await answer.json();
      body.files.forEach((file) => file && (file.hasNewVersion = true));
      return new Response(JSON.stringify(body), { headers: answer.headers });
    };
  })()`);
  await js(`window.dispatchEvent(new Event("focus"))`);
  await until(`!!document.querySelector(".ProseMirror .media .under .link")`, "changed in another program");
  await js(`[...document.querySelectorAll(".ProseMirror .media .under .link")].find((button) => button.textContent.trim() === "Discard").click()`);
  await until(`!!document.querySelector(".ProseMirror dialog[open] h2")?.textContent.includes("chloroplast.png")`, "the question names the file");
  await both("discard-asks");
  await press("Escape");
  await until(`!document.querySelector(".ProseMirror dialog")`, "closed without discarding");
  await js(`window.fetch = window.realFetch; window.dispatchEvent(new Event("focus"))`);

  // Copying in.
  await js(caretAtEnd);
  await js(`media.drop([media.plain("záznam.bin", 40 * 1048576, "x"), media.plain("druhý.zip", 1000, "PK")])`);
  await until(`!!document.querySelector(".pending [role=progressbar]")`, "the progress");
  await both("states-copying", ".pending");
  await until(`!document.querySelector(".pending")`, "copied");
  await size(1024, 640);
  console.log("ok media");
}
