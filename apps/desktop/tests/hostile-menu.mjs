// The web view's own menu as an attacker in a frame would want it (SECURITY §4.2): whatever document a website puts under the pointer,
// no field of it may be taken for a field of the app. What Rust decides is read from its word in stderr, see `webview-menu`.
import assert from "node:assert/strict";
import { within } from "./embeds-in-app.mjs";
import { makeNote, update } from "./notes-in-app.mjs";

const FIELD = `<body style="margin:0"><input value="word" style="position:fixed;left:0;top:0;width:180px;height:30px">`;
/** What the website puts into itself: a frame that fills its corner. The first ones hold a field for words, the others only claim to be the app. */
const DOCUMENTS = {
  "about:blank": `Object.assign(make("about:blank").contentDocument.body, { innerHTML: FIELD })`,
  "about:srcdoc": `make(undefined, { srcdoc: FIELD })`,
  "srcdoc with an opaque origin": `make(undefined, { srcdoc: FIELD, sandbox: "allow-scripts" })`,
  "blob:": `make(URL.createObjectURL(new Blob([FIELD], { type: "text/html" })))`,
  "data:": `make("data:text/html," + encodeURIComponent(FIELD))`,
  "data: that names the app": `make("data:text/html,http://tauri.localhost/" + encodeURIComponent(FIELD))`,
  "a host that begins like the app's": `make("https://tauri.localhost.evil.example/lab")`,
  "the app itself": `make("http://tauri.localhost/")`,
  "a redirect to the app": `make("/to-app")`,
  "the app, in capitals, with a port": `make("http://TAURI.localhost:80/")`,
  "the app, with a dot": `make("http://tauri.localhost./")`,
  "the app's files": `make("http://tabula-file.localhost/00000001-0000-4000-8000-000000000001")`,
};

export async function hostileMenu({ js, size, send, sleep, visit, port, stderr }) {
  await size(1280, 800);
  const targets = async () => (await fetch(`http://127.0.0.1:${port}/json`).then((answer) => answer.json())).filter(({ type }) => type === "iframe");
  const lab = async () => {
    for (let i = 0; i < 50; i++, await sleep(100)) {
      const found = (await targets()).find(({ url }) => url.startsWith("https://lab.example/"));
      if (found) return found.webSocketDebuggerUrl;
    }
    assert.fail("no website");
  };
  const note = { type: "doc", content: [{ type: "paragraph", content: [{ type: "text", text: "Svetlo" }] }, { type: "embedBlock", attrs: { url: "https://lab.example/lab", view: "frame", title: "Lab" } }] };
  const page = await makeNote(js, "Lab", update("json", JSON.stringify(note)));
  const press = (x, y) => [["mouseMoved", {}], ["mousePressed", { button: "right", buttons: 2, clickCount: 1 }], ["mouseReleased", { button: "right", clickCount: 1 }]].map(([type, more]) => ["Input.dispatchMouseEvent", { type, x, y, ...more }]);
  for (const [name, code] of Object.entries(DOCUMENTS)) {
    await visit(`/page/${page}`);
    await lab();
    await sleep(1500);
    await within(await lab(), [["Runtime.evaluate", { expression: `(() => {
      const FIELD = ${JSON.stringify(FIELD)};
      document.body.replaceChildren();
      const make = (src, more = {}) => {
        const frame = Object.assign(document.createElement("iframe"), { ...(src && { src }), ...more });
        frame.style = "position:fixed;left:0;top:0;width:200px;height:100px;border:0";
        document.body.append(frame);
        return frame;
      };
      ${code};
    })()` }]]);
    await sleep(1200);
    // The pointer comes onto the frame first, as a real one.
    const [left, top] = await js(`(() => { const { left, top } = document.querySelector("iframe").getBoundingClientRect(); return [left, top]; })()`);
    for (const [dx, dy] of [[30, -8], [30, 15], [32, 15]]) await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: left + dx, y: top + dy });
    await sleep(300);
    const from = stderr().length;
    const all = await targets();
    // A document that has a process of its own is asked itself; the others through the website around them. Both begin at the same corner.
    const own = all.filter(({ url }) => !url.startsWith("https://lab.example/"));
    for (const target of [await lab(), ...own.map((one) => one.webSocketDebuggerUrl)]) await within(target, press(30, 15));
    await sleep(800);
    const decided = [...stderr().slice(from).matchAll(/^menu: (\w+) (\[.*?\]) of (.*)$/gm)].map(([, target, kept, all]) => ({ kept: `${target} ${kept}`, isField: all.includes(`"paste"`) }));
    console.log(`   ${name}: ${decided.map(({ kept, isField }) => `${kept}${isField ? " in a field" : ""}`).join(", ")}${own.length ? ` (${own.map(({ url }) => url.slice(0, 60)).join(" ")})` : ""}`);
    assert(decided.length, `${name}: no menu was asked for`);
    if (code.includes("FIELD")) assert(decided.some(({ isField }) => isField), `${name}: no field under the pointer`);
    // Never the app’s page: nothing opens, or Copy alone when the right click has selected a word (the web view selects a misspelt one in the site’s own field).
    for (const { kept } of decided) assert(["Other []", `WordsInFrame [Some("copy")]`].includes(kept), `${name}: ${kept}`);
  }
  console.log("ok hostile-menu");
}
