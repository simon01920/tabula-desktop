// Which element answers a right click (lib/ui/offers.ts). The menu itself is checked in the app (render-check.mjs, menus).
import "./dom.ts";
import assert from "node:assert/strict";
import test from "node:test";
import { answer, area, isTextField, listed, offer } from "../src/lib/ui/offers.ts";

document.body.innerHTML = `<div data-region="page"><div class="pad">
  <h1>Notes</h1>
  <ul><li><a>A page</a><input type="checkbox"><div popover><button>In a menu</button></div></li></ul>
  <input type="search"><textarea></textarea>
  <div contenteditable="true"><p>text</p><ul><li><input type="checkbox" class="tick"></li></ul><figure contenteditable="false"><b>card</b></figure></div>
</div></div><dialog><button>Save</button></dialog>`;
const at = (selector: string) => document.querySelector(selector)!;
const named = (label: string) => () => [{ label }];
const says = (selector: string, dialog: Element | null = null) => answer(at(selector), dialog)?.();

test("the innermost element with commands answers, the area where nothing else does", () => {
  const offArea = area(named("New page"))(at(".pad"));
  const offRow = offer(named("Open"))(at("li"));
  assert.deepEqual(says("a"), [{ label: "Open" }]);
  assert.deepEqual(says("input[type=checkbox]"), [{ label: "Open" }], "inside it");
  assert.deepEqual(says("h1"), [{ label: "New page" }]);
  assert.equal(says("[popover] button"), undefined, "a menu has none of its own");
  assert.equal(says("body"), undefined);
  assert.equal(says("a", at("dialog")), undefined, "behind a dialog");
  offer(named("Save"))(at("dialog"));
  assert.deepEqual(says("dialog button", at("dialog")), [{ label: "Save" }]);
  offRow();
  assert.deepEqual(says("a"), [{ label: "New page" }]);
  offArea();
  assert.equal(says("h1"), undefined);
});

test("the view that leaves takes only its own area with it", () => {
  const old = area(named("old"))(at(".pad"));
  area(named("new"))(at("h1"));
  old();
  assert.deepEqual(says("h1"), [{ label: "new" }]);
});

test("what is not there is left out, a disabled one stays with its reason", () => {
  assert.deepEqual(listed([false, undefined, "", null, { label: "Mark me absent", reason: "Not started" }]), [{ label: "Mark me absent", reason: "Not started" }]);
});

test("only fields for words keep the web view's menu", () => {
  assert.deepEqual(["input[type=search]", "textarea", "input[type=checkbox]", "a"].map((selector) => isTextField(at(selector))), [true, true, false, false]);
  assert.deepEqual(["p", ".tick", "figure b"].map((selector) => isTextField(at(selector))), [true, false, false], "in the note's text: a tick box and a card are not places for words");
});
