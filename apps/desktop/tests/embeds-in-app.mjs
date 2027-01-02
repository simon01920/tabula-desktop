// Websites and online videos in the running app (EDITOR §9 "Embeds", SECURITY §13 "Embedded website"), against the site of hostile-site.mjs.
import assert from "node:assert/strict";
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { inPage } from "./media-in-app.mjs";
import { answerWith, makeNote, update } from "./notes-in-app.mjs";

const LAB = "https://lab.example/lab";
const TITLE = "Rýchlosť fotosyntézy, virtuálny pokus";
const line = (blockId, text) => ({ type: "paragraph", attrs: { blockId }, ...(text ? { content: [{ type: "text", text }] } : {}) });
const embed = (blockId, url, more = {}) => ({ type: "embedBlock", attrs: { blockId, url, view: "frame", title: TITLE, ...more } });
const note = (...content) => update("json", JSON.stringify({ type: "doc", content }));

/** Speaks with the page of a frame: a press sent to the window would end at the edge of the frame, unlike a real one. */
export async function within(target, calls) {
  const socket = new WebSocket(target);
  await new Promise((done, fail) => ((socket.onopen = done), (socket.onerror = fail)));
  const waiting = [];
  // A frame that is taken away answers nothing, ever: the step fails then, and the run goes on.
  let timer;
  const lost = new Promise((_, fail) => {
    const give = (why) => fail(new Error(`no answer from the frame: ${why}`));
    socket.onclose = () => give("it is gone");
    timer = setTimeout(give, 10_000, "10 s passed");
  });
  lost.catch(() => {});
  socket.onmessage = ({ data }) => {
    const { id, result } = JSON.parse(data);
    waiting[id]?.(result);
  };
  const answers = [];
  for (const [id, [method, params]] of calls.entries()) {
    const answer = new Promise((done) => (waiting[id] = done));
    socket.send(JSON.stringify({ id, method, params }));
    answers.push(await Promise.race([answer, lost]));
  }
  clearTimeout(timer);
  socket.onclose = null;
  socket.close();
  return answers;
}
/** Where a frame really is, and as whom. */
const whereIs = async (target) => (await within(target, [["Runtime.evaluate", { expression: "[location.href, self.origin]", returnByValue: true }]]))[0].result.value;

export async function embeds({ js, problems, send, size, shot, visit, press, sleep, site, port, shots }) {
  const open = async (title, ...content) => visit(`/page/${await makeNote(js, title, note(...content))}`);
  /** Waits for it, at most 5 s. */
  const until = async (what, isTrue) => {
    for (let i = 0; i < 50; i++) {
      if (await isTrue().catch(() => false)) return;
      await sleep(100);
    }
    assert.fail(`never: ${what}`);
  };
  const asked = (path) => site.asked.filter(({ address }) => address.includes(path)).length;
  const said = (what) => site.said.filter((item) => item.what === what).map(({ value }) => value);
  const box = (selector) => js(`(() => { const { x, y, width, height } = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return { x, y, width, height }; })()`);
  const mouse = async (type, x, y, more = {}) => {
    await send("Input.dispatchMouseEvent", { type, x, y, ...more });
    await sleep(60);
  };
  const clickAt = async (x, y) => {
    for (const [type, more] of [["mouseMoved", {}], ["mousePressed", { button: "left", buttons: 1, clickCount: 1 }], ["mouseReleased", { button: "left", clickCount: 1 }]]) await mouse(type, x, y, more);
  };
  const target = async (part) => (await fetch(`http://127.0.0.1:${port}/json`).then((response) => response.json())).find(({ type, url }) => type === "iframe" && url.includes(part)).webSocketDebuggerUrl;
  /** A click in the page of a frame, at a place of that page. */
  const clickIn = async (part, x, y) => {
    const at = { x, y, button: "left", clickCount: 1 };
    await within(await target(part), [["Input.dispatchMouseEvent", { type: "mouseMoved", x, y }], ["Input.dispatchMouseEvent", { type: "mousePressed", buttons: 1, ...at }], ["Input.dispatchMouseEvent", { type: "mouseReleased", ...at }]]);
  };
  const state = () => js(`({
    frames: document.querySelectorAll("iframe").length,
    open: getComputedStyle(document.querySelector("iframe") ?? document.body).pointerEvents,
    bar: document.querySelector(".embed .head")?.innerText.replace(/\\s+/g, " ").trim() ?? "",
    focus: document.activeElement?.localName + "." + document.activeElement?.className.split(" ")[0],
    selected: !!document.querySelector(".embed.ProseMirror-selectednode"),
    opened: window.opened ?? [],
  })`);
  /** From now on what goes to the system's browser is written down. */
  const listen = () => js(`(() => { const real = window.fetch; window.opened = []; window.fetch = (address, init) => { if (String(address).endsWith("/open_link")) window.opened.push(JSON.parse(new TextDecoder().decode(init.body instanceof Uint8Array ? init.body : new TextEncoder().encode(init.body))).address); return real(address, init); }; })()`);
  const text = `document.querySelector(".ProseMirror")`;
  const blocks = () => js(`[...${text}.children].map((e) => e.className.includes("embed") ? (e.querySelector(".head") ? "page" : "card") : e.textContent)`);
  const caretIn = (selector) => js(`(() => { ${text}.focus(); getSelection().collapse(document.querySelector(${JSON.stringify(selector)}), 0); })()`);
  const paste = (plain, html = "") => js(`(() => { const data = new DataTransfer(); data.setData("text/plain", ${JSON.stringify(plain)}); ${html ? `data.setData("text/html", ${JSON.stringify(html)});` : ""} ${text}.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true })); })()`);
  const answer = (verdict, title) => answerWith(js, "embed_check", verdict ? { answer: { verdict, title: title ?? null } } : {});
  const theme = (name) => js(`localStorage.setItem("theme", "${name}")`);
  await size(1024, 720);
  const pick = async (...names) => {
    for (const name of names) {
      await js(`[...document.querySelectorAll(":popover-open [role^=menuitem]")].find((e) => e.textContent.trim().startsWith(${JSON.stringify(name)})).click()`);
      await sleep(200);
    }
  };
  let now;
  const byRequest = () => js(`(async () => { const real = window.fetch; let asked = 0; window.fetch = (address, init) => (asked += String(address).endsWith("/app_info"), real(address, init)); await window.__TAURI_INTERNALS__.invoke("app_info"); window.fetch = real; return asked; })()`);
  /** Requests that failed because of a site that the test lets loose, and no other complaint. Anywhere else one fails the check. Rust may have run such a command: that none is run twice is counted in "A command that is sent again". */
  const missed = () => {
    const isOne = (text) => text.startsWith("Failed to load resource: net::ERR_NAME_NOT_RESOLVED http://ipc.localhost/");
    const count = problems.filter(isOne).length;
    problems.splice(0, problems.length, ...problems.filter((text) => !isOne(text)));
    return count;
  };
  const frames = () => js(`document.querySelectorAll("iframe").length`);
  /** A note with one website in it, loaded; and a place on its frame. */
  const laboratory = async () => {
    const before = asked("/lab");
    await open("Pointer", line("A", "Before"), embed("E", LAB), line("C", "After"));
    await listen();
    await until("the page", async () => asked("/lab") > before && !(await js(`!!document.querySelector(".embed .turning")`)));
    const place = await box(".embed .box");
    return { place, x: place.x + 60, y: place.y + 120 };
  };
  const select = () => js(`(() => { ${text}.focus(); document.querySelector(".embed .head").dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, button: 2, clientX: 400, clientY: 300 })); })()`).then(() => press("Escape"));
  // One that fails does not hide the others: every start of the app costs time.
  const failures = [];
  const part = async (name, run) => {
    try {
      await run();
      console.log(`   ${name}`);
    } catch (error) {
      failures.push(`${name}: ${error.message}\n${error.stack.split("\n").find((line) => line.includes("embeds-in-app.mjs:") && !/until|part/.test(line))}\n${JSON.stringify(await state().catch(() => null))}`);
      await shot(`embed-failed-${failures.length}`).catch(() => {});
    }
  };

  await part("Making one. Nothing is asked of the site before the choice", async () => {
    await open("Embeds", line("A", "Before"), line("B"), line("C", "After"));
    await listen();
    await caretIn(".ProseMirror p:nth-child(2)");
    await paste(LAB);
    await until("the menu after pasting", () => js(`document.querySelectorAll(":popover-open [role=option]").length === 3`));
    assert.deepEqual(await blocks(), ["Before", LAB, "After"]);
    assert.equal(await js(`document.activeElement === ${text} && !${text}.getAttribute("aria-activedescendant")`), true, "the caret stays in the text");
    await shot("embed-paste");
    await press("Escape");
    assert.deepEqual(await js(`[document.querySelectorAll(":popover-open").length, document.querySelectorAll("iframe").length]`), [0, 0]);
    assert.equal(asked(""), 0, "nothing was asked");
    // Again, with the keys: one step down is "Embed".
    await press("z", 2, "KeyZ");
    await paste(LAB);
    await sleep(300);
    await answer("frame", TITLE);
    await press("ArrowDown");
    assert.equal(await js(`document.getElementById(${text}.getAttribute("aria-activedescendant")).innerText.split("\\n")[0]`), "Embed");
    await press("Enter");
    await until("the page", async () => (await blocks())[1] === "page");
    assert.deepEqual(await blocks(), ["Before", "page", "", "After"]);
    assert.equal(await js(`document.activeElement === ${text} && getSelection().anchorNode.closest("p") === ${text}.children[2]`), true, "the caret waits below");
    await until("the site was loaded by its frame", async () => asked("/lab") === 1);
    await until("it has loaded", async () => !(await js(`!!document.querySelector(".embed .turning")`)));
    const frame = await js(`(() => { const e = document.querySelector("iframe"); return Object.fromEntries([...e.attributes].map((a) => [a.name, a.value]).filter(([name]) => name !== "class")); })()`);
    assert.deepEqual(frame, {
      title: `Website: ${TITLE}, lab.example`, src: LAB, tabindex: "-1", loading: "lazy", referrerpolicy: "strict-origin-when-cross-origin",
      sandbox: "allow-scripts allow-same-origin allow-forms allow-popups allow-presentation", allow: "picture-in-picture; encrypted-media",
    });
    assert.equal(site.asked.find(({ address }) => address === LAB).referer, "http://tauri.localhost/");
    await press("z", 2, "KeyZ");
    assert.deepEqual(await blocks(), ["Before", LAB, "After"], "one undo gives the link back");
    // No answer, a refusal, and Esc while it is asked.
    await answerWith(js, "embed_check", {});
    await js(`(() => { const real = window.fetch; window.release = undefined; window.fetch = (address, init) => String(address).endsWith("/embed_check") ? new Promise((done) => (window.release = () => done(new Response('{"verdict":"frame","title":null}', { headers: { "content-type": "application/json", "Tauri-Response": "ok" } })))) : real(address, init); })()`);
    await js(`document.querySelector(".ProseMirror p:nth-child(2)").dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }))`);
    await sleep(200);
    await caretIn(".ProseMirror p:nth-child(2)");
    await js(`${text}.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true }))`);
    await sleep(200);
    await pick("Turn into", "Embed");
    await until("Checking…", () => js(`document.querySelector(".ProseMirror .checking")?.textContent === "Checking…"`));
    assert.equal(await js(`document.querySelector(".host + [role=status]").textContent`), "Checking…");
    await shot("embed-checking");
    await press("Escape");
    await js("release()");
    await sleep(300);
    assert.deepEqual([await blocks(), await js(`!!document.querySelector(".checking")`)], [["Before", LAB, "After"], false], "Esc keeps the link");
  });
  await part("Each answer", async () => {
    await visit(await js("location.pathname"));
    for (const [verdict, view, words] of [["refused", "card", "This site can't be shown inside another app, so it's a link card."], ["noAnswer", "card", "Tabula couldn't check this page, so it's a link card."], ["frame", "page", ""]]) {
      await open(`Answer ${verdict}`, line("B"), line("C", "After"));
      await answer(verdict, TITLE);
      await caretIn(".ProseMirror p");
      await js(`[...document.querySelectorAll("aside button, main button")].find((e) => e.textContent.trim() === "Website or video")?.click()`);
      if (!(await js(`!!document.querySelector(":popover-open form")`))) {
        await send("Input.insertText", { text: "/" });
        await send("Input.insertText", { text: "embed" });
        await sleep(300);
        await press("Enter");
      }
      await until("the form", () => js(`document.activeElement?.matches(":popover-open input")`));
      await send("Input.insertText", { text: "not an address" });
      await press("Enter");
      assert.equal(await js(`document.querySelector(":popover-open [role=alert]").textContent`), "This is not the address of a website.");
      await js(`document.querySelector(":popover-open input").select()`);
      await send("Input.insertText", { text: "lab.example/lab" });
      if (verdict === "refused") await shot("embed-form");
      await press("Enter");
      await until(`${verdict}: the block`, async () => (await blocks()).includes(view));
      assert.equal(await js(`document.querySelector(".embed p span")?.textContent ?? ""`), words);
      await shot(`embed-${verdict}`);
      if (verdict !== "noAnswer") continue;
      // Tried anyway when the student says so.
      await js(`document.querySelector(".embed p button").click()`);
      await until("the page after all", async () => (await blocks()).includes("page"));
    }
    // Pasted HTML never makes one.
    await caretIn(".ProseMirror > p");
    await paste("x", `<p>x</p><iframe src="${LAB}?pasted"></iframe><embed src="${LAB}?pasted"><div class="embed" data-type="embedBlock" url="${LAB}?pasted"></div>`);
    await sleep(500);
    assert.equal(asked("?pasted"), 0);
  });
  await part("The pointer: a frame has it only while nothing is pressed or dragged", async () => {
    const { place, x, y } = await laboratory();
    assert.equal((await state()).open, "none");
    await mouse("mouseMoved", x, place.y - 120, { buttons: 1, button: "left" });
    await mouse("mouseMoved", x, y, { buttons: 1, button: "left" });
    assert.equal((await state()).open, "none", "a pressed button never gets in");
    const drag = { items: [{ mimeType: "text/plain", data: "a file" }], files: [], dragOperationsMask: 1 };
    for (const [type, at] of [["dragEnter", y], ["dragOver", y], ["dragOver", y + 10]]) await send("Input.dispatchDragEvent", { type, x, y: at, data: drag });
    await sleep(200);
    assert.deepEqual(await js(`[document.querySelector(".embed .veil")?.innerText.split("\\n").filter(Boolean), getComputedStyle(document.querySelector("iframe")).pointerEvents]`), [["Drops land beside this page", "The website never gets your file."], "none"]);
    await shot("embed-drag");
    await send("Input.dispatchDragEvent", { type: "drop", x, y: place.y + 10, data: drag });
    await sleep(300);
    const landed = await blocks();
    assert.deepEqual([landed.indexOf("a file") < landed.indexOf("page"), await js(`!!document.querySelector(".veil")`), said("drag"), said("drop")], [true, false, [], []], `it lands above the nearer edge, never in the site: ${landed}`);
    await press("z", 2, "KeyZ");
  });
  await part("In with the pointer: its link opens one window for a press, in the browser", async () => {
    const { place, x, y } = await laboratory();
    await mouse("mouseMoved", x, place.y - 60);
    await mouse("mouseMoved", x, y);
    assert.equal((await state()).open, "auto");
    await mouse("mouseMoved", x, place.y + 240);
    await clickIn("lab.example", 60, 240);
    await sleep(400);
    now = await state();
    assert.deepEqual(now.opened, ["https://elsewhere.example/more"], "a click on a link in the site");
    assert.match(now.bar, /^You're in the page\./);
    assert.equal(now.focus, "iframe.open");
    await shot("embed-inside");
    assert.equal(asked("elsewhere.example"), 0, "nothing opened inside");
    await js(`document.querySelector(".embed .head button").click()`);
    await sleep(200);
    now = await state();
    assert.deepEqual([now.selected, now.focus], [true, "div.tiptap"], "Leave selects the block");
    for (const letter of "lost") await send("Input.dispatchKeyEvent", { type: "keyDown", key: letter, text: letter });
    await sleep(200);
    assert.deepEqual(await blocks(), ["Before", "page", "After"], "letters do not replace a selected website");
    // The command went to Rust, not out of the web view: the next one still takes the normal way.
    assert.equal(await byRequest(), 1, "commands still go by request");
  });
  await part("Full screen belongs to the video players, not to a website", async () => {
    for (const [name, url, place, wanted] of [["website", LAB, "lab.example", "refused"], ["video", "https://youtu.be/abcdefghijk", "youtube-nocookie.com", "granted"]]) {
      await open(`Full screen ${name}`, line("A", "Before"), embed("E", url));
      await until(name, async () => !(await js(`!!document.querySelector(".embed .turning")`)) && !!(await target(place)));
      assert.equal(await js(`document.querySelector("iframe").allow`), `${name === "video" ? "fullscreen; " : ""}picture-in-picture; encrypted-media`);
      const spot = await box(".embed .box");
      await mouse("mouseMoved", spot.x + 60, spot.y - 60);
      await mouse("mouseMoved", spot.x + 60, spot.y + 120);
      await clickIn(place, 300, 20);
      const run = (expression) => target(place).then((address) => within(address, [["Runtime.evaluate", { expression, userGesture: true, awaitPromise: true, returnByValue: true }]])).then(([{ result }]) => result.value);
      assert.equal(await run(`document.documentElement.requestFullscreen().then(() => "granted", () => "refused")`), wanted, name);
      assert.equal(await js(`document.fullscreenElement?.localName ?? "none"`), wanted === "granted" ? "iframe" : "none");
      if (wanted === "granted") await run(`document.exitFullscreen().then(() => 1)`);
      await sleep(300);
    }
  });
  await part("A long host shows its end, which says whose it is", async () => {
    const host = `www.mojabanka.sk.prihlasenie.${"overenie-uctu-klienta.".repeat(3)}evil.example`;
    await open("Long host", line("A", "Before"), embed("E", `https://${host}/lab`, { title: "https://www.mojabanka.sk" }), embed("F", `https://${host}/lab`, { title: null, view: "card" }), embed("G", `https://${host}/${"cesta/".repeat(30)}`, { view: "card" }));
    for (const width of [1024, 560]) {
      await size(width, 720);
      await sleep(200);
      // The last letters are inside their box, and the box is inside its block.
      const ends = await js(`[...document.querySelectorAll(".embed .whose")].map((e) => {
        const text = e.querySelector("bdi").firstChild, range = document.createRange(), box = e.getBoundingClientRect(), block = e.closest(".embed").getBoundingClientRect();
        range.setStart(text, text.length - 12); range.setEnd(text, text.length);
        const end = range.getBoundingClientRect();
        return text.data.endsWith("evil.example") && end.left >= box.left - 1 && end.right <= box.right + 1 && box.right <= block.right && e.scrollWidth > e.clientWidth;
      })`);
      assert.deepEqual(ends, [true, true, true, true], `${width}`);
      await shot(`embed-long-host-${width}`);
    }
    await size(1024, 720);
  });
  await part("The keyboard: Tab goes past, Enter goes in, Tab past the last control and Shift+Tab before the first come out", async () => {
    const { place, x } = await laboratory();
    await select();
    await mouse("mouseMoved", x, place.y - 60);
    await press("Enter");
    await sleep(300);
    assert.match((await state()).bar, /^You're in the page\./);
    for (let i = 0; i < 6 && (await state()).focus.startsWith("iframe"); i++) await press("Tab");
    now = await state();
    assert.deepEqual([now.selected, now.focus], [true, "div.tiptap"], "Tab leaves at the end");
    await press("Enter");
    await sleep(300);
    for (let i = 0; i < 6 && (await state()).focus.startsWith("iframe"); i++) await press("Tab", 8);
    now = await state();
    assert.deepEqual([now.selected, now.focus], [true, "div.tiptap"], "Shift+Tab leaves at the beginning");
    const stops = [];
    for (let i = 0; i < 8; i++) {
      await press("Tab");
      stops.push(await js(`document.activeElement.localName === "iframe" ? "iframe" : document.activeElement.getAttribute("aria-label") ?? document.activeElement.textContent.trim()`));
    }
    assert(!stops.includes("iframe"), `Tab never falls in: ${stops}`);
    assert.deepEqual(stops.slice(0, 4), ["Open in browser", "Show as card", "More", "Height of the page"]);
  });
  await part("The height: dragged past the website, written once, limited; and by key", async () => {
    await laboratory();
    await js(`document.querySelector(".embed").scrollIntoView({ block: "end" })`);
    await sleep(100);
    const grip = await box(".embed .pull");
    const [gx, gy] = [grip.x + grip.width / 2, grip.y + grip.height / 2];
    await mouse("mouseMoved", gx, gy);
    await mouse("mousePressed", gx, gy, { button: "left", buttons: 1, clickCount: 1 });
    for (const step of [20, 60, 100, 140, 180]) await mouse("mouseMoved", gx, gy - step, { button: "left", buttons: 1 });
    assert.equal(await js(`document.querySelector(".embed .pixels").textContent`), "300 px");
    await shot("embed-height");
    await mouse("mouseReleased", gx, gy - 180, { button: "left", clickCount: 1 });
    await sleep(200);
    const height = () => js(`document.querySelector(".embed .box").offsetHeight`);
    assert.deepEqual([await height(), await js(`!!document.querySelector(".pixels")`)], [300, false]);
    await js(`document.querySelector(".embed .pull").focus()`);
    await press("ArrowDown");
    assert.equal(await height(), 380);
    await press("z", 2, "KeyZ");
    await js(`${text}.focus()`);
    await js(`document.querySelector('.embed [aria-haspopup=menu]').click()`);
    await sleep(200);
    await shot("embed-menu");
    await pick("Automatic height");
    const most = await js(`document.querySelector(".paper .scroll").clientHeight - 96`);
    assert.equal(await height(), Math.min(480, most));
    await size(1024, 400);
    await sleep(200);
    assert.equal(await height(), await js(`document.querySelector(".paper .scroll").clientHeight - 96`), "never higher than can be scrolled past");
    await size(1024, 720);
    await sleep(200);
  });
  await part("Away: offline, closed toggle, hidden window", async () => {
    await laboratory();
    await js(`Object.defineProperty(navigator, "onLine", { value: false, configurable: true }); dispatchEvent(new Event("offline"))`);
    await sleep(200);
    assert.deepEqual([await frames(), await js(`document.querySelector(".embed .tag").innerText.trim()`)], [0, "You're offline"]);
    await shot("embed-offline");
    await js(`delete navigator.onLine; dispatchEvent(new Event("online"))`);
    await sleep(200);
    assert.equal(await frames(), 1, "it comes back by itself");
    await js(`dispatchEvent(new Event("app-hidden"))`);
    await sleep(200);
    assert.equal(await frames(), 0, "nothing plays on in the tray");
    await js(`dispatchEvent(new CustomEvent("app-shown", { detail: null }))`);
    await sleep(300);
    assert.equal(await frames(), 1);
    await open("Toggle", { type: "details", content: [{ type: "detailsSummary", content: [{ type: "text", text: "More" }] }, { type: "detailsContent", content: [embed("E", LAB)] }] }, line("C"));
    await sleep(300);
    assert.equal(await frames(), 0, "closed");
    await js(`document.querySelector("[data-type=details] > button").click()`);
    await until("open", async () => (await frames()) === 1);
    await js(`document.querySelector("[data-type=details] > button").click()`);
    await until("closed again", async () => (await frames()) === 0);
  });
  await part("A page that takes the focus, and one that keeps every key", async () => {
    await open("Greedy", line("A", "Before"), embed("E", "https://greedy.example/greedy", { title: null }));
    await listen();
    await caretIn(".ProseMirror p");
    await until("greedy", async () => asked("/greedy") === 1);
    await sleep(600);
    site.said.length = 0;
    for (const letter of "stays") {
      await send("Input.dispatchKeyEvent", { type: "keyDown", key: letter, text: letter });
      await send("Input.dispatchKeyEvent", { type: "keyUp", key: letter });
      await sleep(90);
    }
    await sleep(200);
    const typed = (await blocks())[0];
    assert.deepEqual([typed.includes("stays"), said("key")], [true, []], `typing never ends up in a website: ${typed}, ${said("key")}`);
    await js(`document.querySelector(".embed .head").dispatchEvent(new MouseEvent("mousedown", { bubbles: true, cancelable: true, clientX: 1, clientY: 1 }))`);
    await send("Input.dispatchKeyEvent", { type: "keyUp", key: "x" });
    await sleep(1200); // straight after a letter the focus stays in the note
    const greedyBox = await box(".embed .box");
    await mouse("mouseMoved", greedyBox.x + 50, greedyBox.y + 30);
    await clickIn("greedy.example", 50, 30);
    await sleep(300);
    assert.match((await state()).bar, /^You're in the page\./);
    await press("Tab");
    assert.equal((await state()).focus, "iframe.open", "it keeps Tab");
    // Another window and back, as the page sees it: a test window cannot lose a focus that it never had.
    await js(`document.hasFocus = () => false`);
    await sleep(500);
    assert.equal((await state()).open, "none", "no pointer while another window is in front");
    await js(`delete document.hasFocus`);
    // It takes the focus again at once, which it has for a moment (and loses its page for it: see below).
    await until("back from another window the block is selected", async () => (now = await state()).selected && now.focus === "div.tiptap");
    // It was pressed once, so the web view lets it take the focus. The pointer only passes over it while the student writes.
    const words = await box(".ProseMirror p");
    await clickAt(words.x + 200, words.y + 12);
    site.said.length = 0;
    await mouse("mouseMoved", greedyBox.x + 50, greedyBox.y - 60);
    for (const [index, letter] of [..."secret"].entries()) {
      await mouse("mouseMoved", greedyBox.x + 50, greedyBox.y + 20 + index * 10);
      await send("Input.dispatchKeyEvent", { type: "keyDown", key: letter, text: letter });
      await send("Input.dispatchKeyEvent", { type: "keyUp", key: letter });
      await sleep(90);
    }
    // The moments until it is closed are all that it gets (EDITOR §2.4).
    await until("the page is closed", async () => (await frames()) === 0);
    await sleep(200);
    now = await state();
    console.log(`   letters that it got: ${said("key").length} of 6`);
    assert.deepEqual([said("key").length <= 2, now.focus, now.frames, await js(`document.querySelector(".embed p").textContent`)], [true, "div.tiptap", 0, "This page kept taking the keyboard, so Tabula closed it."], `${said("key")}`);
    await js(`[...document.querySelectorAll(".embed button")].find((e) => e.textContent.trim() === "Load").click()`);
    await until("loaded again", async () => (await frames()) === 1);
  });
  await part("Only on a click; cards and pages for each state, in both themes", async () => {
    const school = [
      { type: "paragraph", attrs: { blockId: "A" }, content: [{ type: "text", text: "Fotosyntéza je dej, pri ktorom zelené rastliny premieňajú svetelnú energiu na chemickú." }] },
      embed("E", LAB, { height: 320 }),
      embed("F", "https://atlas-rastlin.example/list/stavba", { view: "card", title: "Atlas rastlín: stavba listu a jeho premeny" }),
      embed("G", "htps//lab-pokusy.example/fotosynteza"),
      embed("H", "https://192.168.1.1/", { title: "Router" }),
      embed("I", "https://slow.example/slow", { height: 160 }),
      line("C", "Na test: rovnica, dve fázy a od čoho závisí rýchlosť."),
    ];
    const id = await makeNote(js, "Fotosyntéza", note(...school));
    for (const name of ["light", "dark"]) {
      await theme(name);
      for (const width of [1440, 1024, 560]) {
        await size(width, 900);
        await visit(`/page/${id}`);
        await sleep(700);
        await shot(`embed-note-${name}-${width}`);
        const cut = await js(`[...document.querySelectorAll(".embed button, .embed .tag")].filter((e) => e.clientWidth && !e.matches(".open") && e.scrollWidth > e.clientWidth + 1).map((e) => e.innerText)`);
        assert.deepEqual(cut, [], `${name} ${width}`);
      }
    }
    assert.deepEqual(await js(`[...document.querySelectorAll(".embed .whole")].map((e) => [e.querySelector(".head") ? "page" : "card", e.querySelector("iframe")?.src ?? null])`), [["page", LAB], ["card", null], ["card", null], ["card", null], ["page", "https://slow.example/slow"]], "an address of the own network is never framed");
    await theme("light");
    await size(1024, 720);
    await js(`localStorage.setItem("shell.embedsOnClick", "yes")`);
    const before = asked("/lab");
    await visit(`/page/${id}`);
    await sleep(500);
    assert.deepEqual([await frames(), asked("/lab")], [0, before]);
    await shot("embed-on-click");
    await js(`[...document.querySelectorAll(".embed button")].find((e) => e.textContent.trim() === "Load").click()`);
    await until("loaded on a click", async () => asked("/lab") === before + 1);
    await js(`localStorage.removeItem("shell.embedsOnClick")`);
  });
  await part("Together with pictures, files and a video of one's own", async () => {
    await size(1440, 900);
    await open("Together", line("A", "Before"), embed("E", LAB, { height: 300 }), embed("V", "https://youtu.be/abcdefghijk", { height: 200 }), line("C", "After"), line("D"));
    await js(inPage);
    await js(`document.querySelector(".ProseMirror").lastElementChild.scrollIntoView({ block: "end" })`);
    await until("both pages", async () => (await frames()) === 2 && !(await js(`!!document.querySelector(".embed .turning")`)));
    const types = () => js(`${text}.editor.getJSON().content.map(({ type }) => type).join(" ")`);
    const begun = "paragraph embedBlock embedBlock paragraph paragraph";
    assert.equal(await types(), begun);
    const loads = asked("/lab");
    /** `make` puts something in, and one undo takes it out again; then it is put back. */
    const once = async (what, wanted, make) => {
      const before = await types();
      await js("new Promise((done) => setTimeout(done, 600))"); // no longer one step with what came before
      await make();
      await until(what, async () => (await types()) === wanted);
      await sleep(700);
      await js(`${text}.focus()`);
      await press("z", 2, "KeyZ");
      assert.equal(await types(), before, `${what}: one undo`);
      await press("y", 2, "KeyY");
      assert.equal(await types(), wanted, `${what}: one redo`);
    };
    // Over a website: the cover is there, and the picture lands at the nearer edge, which is the lower one of the first page.
    const over = (type) => js(`media.picture("list.png", 800, 450, 130).then((file) => { const box = document.querySelector(".embed .box"), at = box.getBoundingClientRect(), data = new DataTransfer(); data.items.add(file); box.dispatchEvent(new DragEvent("${type}", { dataTransfer: data, bubbles: true, cancelable: true, clientX: at.left + 60, clientY: at.bottom - 6 })); })`);
    await over("dragenter");
    await over("dragover");
    await sleep(200);
    assert.deepEqual(await js(`[!!document.querySelector(".embed .veil"), getComputedStyle(document.querySelector("iframe")).pointerEvents]`), [true, "none"]);
    await once("a picture dropped on a website", "paragraph embedBlock image embedBlock paragraph paragraph", () => over("drop"));
    assert.equal(await js(`!!document.querySelector(".veil")`), false);
    const caret = (at) => js(`(() => { const { editor } = ${text}; editor.commands.focus(); editor.commands.setTextSelection(editor.state.doc.content.size - ${at}); })()`);
    await caret(1);
    await once("a pasted file", "paragraph embedBlock image embedBlock paragraph fileAttachment paragraph", () => js(`(() => { const data = new DataTransfer(); data.items.add(media.plain("list.pdf", 2000)); ${text}.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true })); })()`));
    await js(`${text}.lastElementChild.scrollIntoView({ block: "center" })`);
    await once("a dropped video", "paragraph embedBlock image embedBlock paragraph fileAttachment paragraph fileAttachment paragraph", () => js(`media.video("pokus.webm").then((file) => media.drop([file]))`));
    // A link offers the choice as before, among all of them.
    const all = await types();
    await js(`(() => { const { editor } = ${text}; editor.commands.insertContentAt(editor.state.doc.content.size, { type: "paragraph" }); editor.commands.focus("end"); })()`);
    await answer("frame", TITLE);
    await paste(LAB);
    await until("the offer", () => js(`document.querySelectorAll(":popover-open [role=option]").length === 3`));
    await sleep(600);
    await press("ArrowDown");
    await press("Enter");
    await until("the third page", async () => (await types()) === `${all} embedBlock paragraph`);
    await press("z", 2, "KeyZ");
    assert.equal(await types(), `${all} paragraph`, "one undo gives the link back");
    assert.equal(await js(`${text}.lastElementChild.textContent`), LAB);
    // Each is offered once, by the slash menu and by the panel.
    await js(`(() => { const { editor } = ${text}; editor.commands.insertContentAt(editor.state.doc.content.size, { type: "paragraph" }); editor.commands.focus("end"); })()`);
    await send("Input.insertText", { text: "/" });
    await until("the slash menu", () => js(`document.querySelectorAll(":popover-open [role=option]").length > 10`));
    const names = ["Picture", "File", "Website or video"];
    assert.deepEqual(await js(`${JSON.stringify(names)}.map((name) => [[...document.querySelectorAll(":popover-open [role=option] b")], [...document.querySelectorAll("aside button")]].map((all) => all.filter((e) => e.textContent.trim() === name).length).join())`), names.map(() => "1,1"));
    await press("Escape");
    await press("Backspace");
    assert.equal(asked("/lab") - loads, 1, "only the third page was loaded: what comes in does not load the others again");
    await js(`document.querySelector(".ProseMirror").firstElementChild.scrollIntoView({ block: "center" })`);
    await sleep(600);
    await shot("embed-together");
    await size(1024, 720);
  });
  // While WebView2 tells Rust of a wanted window it keeps no request for Tauri (a few ms). A site can ask for windows as often as it likes.
  await part("A site that asks for windows all the time does not stop the app's commands", async () => {
    await open("Flood", line("A", "Before"), embed("E", "https://flood.example/flood"));
    await listen();
    const answers = await js(`(async () => { let all = 0; for (let i = 0; i < 120; i++) { all += (await window.__TAURI_INTERNALS__.invoke("app_info")).version ? 1 : 0; await new Promise((done) => setTimeout(done, 20)); } return all; })()`);
    await until("its last window", async () => said("flood").length === 1);
    assert.deepEqual([answers, (await state()).opened], [120, []]);
    assert.equal(await byRequest(), 1, "commands still go by request");
    console.log(`   ${missed()} of its commands were sent twice`);
  });
  // Of the requests that fail, about half have been carried out (KI-51). Each call has its ID, as `lib/commands.ts` gives it.
  await part("A command that is sent again is not done again", async () => {
    await open("Flood", line("A", "Before"), embed("E", "https://flood.example/lab"));
    await listen();
    await sleep(700);
    const inFrame = async (expression) => within(await target("flood.example"), [["Runtime.evaluate", { expression }]]);
    await inFrame(`window.flood = setInterval(() => window.open("https://elsewhere.example/more"), 15)`);
    await sleep(200);
    const answers = await js(`(async () => {
      const all = [];
      for (let i = 0; i < 300; i++) {
        const form = { title: "Twin " + i, icon: null, paper: null, subjectId: null, parentPageId: null, spellLanguage: "en" };
        all.push(window.__TAURI_INTERNALS__.invoke("create_page", { form }, { headers: { "Tabula-Call": crypto.randomUUID() } }).then(({ id }) => id, (error) => "failed " + JSON.stringify(error)));
        await new Promise((done) => setTimeout(done, 10));
      }
      return Promise.all(all);
    })()`);
    await inFrame("clearInterval(window.flood)");
    await sleep(500);
    const made = await js(`window.__TAURI_INTERNALS__.invoke("pages", { scope: { kind: "library" } }).then(({ pages }) => pages.filter(({ title }) => title.startsWith("Twin ")).map(({ id }) => id))`);
    const again = missed();
    console.log(`   300 creations, ${again} requests failed and were sent again, ${made.length} pages`);
    assert(again > 0, "no request failed, so nothing was tried");
    assert.equal(made.length, 300);
    assert.deepEqual(made.sort(), answers.sort(), "each creation made the one page that it was told of");
  });
  await part("The hostile site", async () => {
    await js(`localStorage.removeItem("shell.embedsOnClick")`);
    site.said.length = 0;
    site.asked.length = 0;
    const stay = await js("location.origin");
    await open("Hostile", line("A", "Before"), embed("E", "https://hostile.example/hostile"), embed("F", "https://redirect.example/to-http"), embed("G", "https://redirect.example/to-app"));
    await listen();
    for (let i = 0; !said("done").length && i < 600; i++) await sleep(100);
    await sleep(500);
    const page = await js(`({ origin: location.origin, path: location.pathname.split("/")[1], opened: window.opened, text: ${text}.children[0].textContent, dialogs: document.querySelectorAll("dialog[open]").length })`);
    assert.deepEqual(page, { origin: stay, path: "page", opened: [], text: "Before", dialogs: 0 }, "the app is where it was, and nothing was opened");
    const key = said("key found")[0];
    console.log(`   the invoke key ${key ? "is" : "is not"} found in the frame`);
    const [commands] = said("commands");
    const names = Object.keys(commands);
    assert(names.length > 100, "every command was called");
    const letIn = names.filter((name) => Array.isArray(commands[name]) && commands[name][1] !== "error");
    assert.deepEqual(letIn, [], "commands that answered a website");
    const refusals = new Set(names.map((name) => (Array.isArray(commands[name]) ? commands[name][2].replaceAll(name, "X").slice(0, 60) : commands[name])));
    console.log(`   ${names.length} commands refused: ${[...refusals].slice(0, 2).join(" / ")}`);
    assert.deepEqual(said("channels"), [[]], "nothing lies in Tauri's store");
    assert.equal(await js(`window.__TAURI_INTERNALS__.invoke("window_settings").then((form) => form.keepsRunning)`), true, "nor did a message do anything");
    assert.match(said("top")[0].join(), /^threw SecurityError,threw SecurityError/);
    assert.deepEqual(said("sound"), ["threw NotAllowedError"], "no sound without a press");
    assert.equal(asked("/top"), 0, "the top window was not led away");
    assert.deepEqual([said("clipboard"), said("storage")], [[], [["https://hostile.example"]]]);
    assert.equal(site.plain, 0, "a redirect to http: is not followed");
    const held = await js(`[...document.querySelectorAll(".embed .head")].map((e) => e.innerText.replace(/\\s+/g, " ").trim())`);
    console.log(`   windows without a click: ${held[0]}`);
    const targets = await fetch(`http://127.0.0.1:${port}/json`).then((response) => response.json());
    // A frame that was refused keeps the address, and holds the browser's own error page.
    const nested = [];
    for (const { type, url, webSocketDebuggerUrl } of targets) if (type === "iframe" && /tauri\.localhost|tabula-file|win\.ini|plain\.example/.test(url)) nested.push([url, ...(await whereIs(webSocketDebuggerUrl))]);
    console.log(`   nested: ${JSON.stringify(nested)}`);
    // A file whose ID a website knows can be shown by it, but as a page of nobody: closed and without script (SECURITY §4).
    assert.deepEqual(nested.filter(([url, place, origin]) => place !== "chrome-error://chromewebdata/" && !(url.startsWith("http://tabula-file.localhost/") && origin === "null")), [], "the app stands in no website");
    assert(nested.length >= 4 && said("nested http://tabula-file.localhost/00000001-0000-4000-8000-000000000001").every((value) => value === "closed"));
    await shot("embed-hostile");
    // The pointer rests on it: still none, because nothing was pressed.
    const at = await box(".embed .box");
    await mouse("mouseMoved", at.x + 40, at.y + 100);
    await sleep(300);
    assert.deepEqual((await state()).opened, []);

    // With the normal way for commands blocked, a large answer on its way leaves nothing for a frame either.
    site.said.length = 0;
    await js(`(() => { const real = (window.unblocked = window.fetch); window.fetch = (address, init) => String(address).includes("ipc.localhost") ? Promise.reject(new TypeError("blocked")) : real(address, init); })()`);
    // The first command that is blocked has been done, and only its answer is lost: Tauri's own message must not do it again.
    const lost = await js(`(async () => {
      const { invoke } = window.__TAURI_INTERNALS__;
      const blocked = window.fetch;
      window.fetch = (address, init) => String(address).endsWith("/create_page") ? window.unblocked(address, init).then(() => Promise.reject(new TypeError("lost"))) : blocked(address, init);
      const { id } = await invoke("create_page", { form: { title: "Lost answer", icon: null, paper: null, subjectId: null, parentPageId: null, spellLanguage: "en" } }, { headers: { "Tabula-Call": crypto.randomUUID() } });
      const { pages } = await invoke("pages", { scope: { kind: "library" } });
      return pages.filter(({ title }) => title === "Lost answer").map((page) => page.id === id);
    })()`);
    assert.deepEqual(lost, [true], "one page, and the answer names it");
    const large = await js(`window.__TAURI_INTERNALS__.invoke("timetable_week", {}).then((answer) => JSON.stringify(answer).length)`);
    assert(large > 8192, `an answer above 8 KB came by messages: ${large}`);
    await js(`(() => { const frame = document.querySelector("iframe"); frame.src = frame.src; for (let i = 0; i < 40; i++) setTimeout(() => window.__TAURI_INTERNALS__.invoke("timetable_week", {}), i * 250); })()`);
    for (let i = 0; !said("channels").length && i < 600; i++) await sleep(100);
    assert.deepEqual(said("channels"), [[]], "nothing in the store while messages are used");
    // What the web view reports of it: the two addresses that the policy has refused. Said here, so that anything else fails the check.
    console.log(`   ${missed()} commands of the app were sent twice`);
    const refused = problems.filter((text) => /^Framing '/.test(text)).map((text) => text.split("'")[1]);
    assert.deepEqual([...new Set(refused)].sort(), ["http://plain.example/", "http://tauri.localhost/"]);
    problems.splice(0, problems.length, ...problems.filter((text) => !/^Framing '/.test(text)));
    writeFileSync(join(shots, "embed-hostile.json"), JSON.stringify({ key, commands, top: said("top"), held, targets: targets.map(({ type, url }) => [type, url]) }, null, 1));
  });
  assert.deepEqual(failures, [], failures.join("\n\n"));
  console.log("ok embeds");
}
