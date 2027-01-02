// Who has the pointer and the focus: the note or a website in it (EDITOR §2.4, SECURITY §4.2). Nothing that happens inside a frame is seen
// here, and nothing in it can be believed: the app looks only at its own page.
import { openAddress } from "../../open.ts";
import { Permit } from "./permit.ts";

const isMac = /Mac/.test(navigator.userAgent);
/** How often it looks. Only while there is a frame. */
const PACE = 100;
/** Away for less than this is no other window: a press in a frame can take the focus from the window for a moment. */
const AWAY = 250;
/**
 * The focus can arrive a moment before the press that brought it is reported. And taken back at once it can go wrong: the app's page then
 * believes to have it while the keys still go to the site (seen 2027-01-01).
 */
const MOMENT = 30;

/** One website on the page. */
export class Frame {
  /** The pointer came onto it without a pressed button: it takes the pointer now. Otherwise the app does, drags above all. */
  isOpen = $state(false);
  /** The focus is in it, and the student brought it there. */
  isInside = $state(false);
  /** Something is dragged over it. */
  isUnder = $state(false);
  /** An address that it wanted to open and was not let. */
  wanted = $state<string>();
  /** It once took the focus without a press. From then on it is shut until the student presses on it or comes in with Enter. */
  isCaught = false;
  /** The student was in it. Only from then on does the web view let it take the focus by itself. */
  isKnown = false;
  /** The player of a known video site, which does nothing of the kind. */
  isPlayer: boolean;
  box: HTMLElement;
  /** Selects the block. */
  leave: () => void;
  /** Takes the page out of the note, down to its card. */
  close: () => void;
  constructor(box: HTMLElement, isPlayer: boolean, leave: () => void, close: () => void) {
    this.close = close;
    this.isPlayer = isPlayer;
    this.box = box;
    this.leave = leave;
  }
  get iframe() {
    return this.box.querySelector("iframe");
  }
}

class Frames {
  #all = new Set<Frame>();
  #permit = new Permit("userActivation" in navigator && !isMac);
  /** Entered with Enter: the focus may go there although the pointer is elsewhere. */
  #asked?: Frame;
  /** Had the focus when Tabula stopped being the active window. */
  #away?: { frame: Frame; since: number };
  #last?: HTMLElement;
  /** Where the focus was sent; it has to arrive there. */
  #owed?: HTMLElement;
  /** Since when a frame has the focus without a reported press. */
  #since?: number;
  #stop?: () => void;

  add(frame: Frame): () => void {
    this.#all.add(frame);
    this.#stop ??= this.#listen();
    return () => {
      this.#all.delete(frame);
      if (this.#asked === frame) this.#asked = undefined;
      if (this.#away?.frame === frame) this.#away = undefined;
      if (this.#all.size) return;
      this.#stop?.();
      this.#stop = undefined;
    };
  }
  /** By keyboard. */
  enter(frame: Frame) {
    this.#asked = frame;
    this.#shut(frame, false);
    frame.iframe?.focus();
    this.#look();
  }
  /** Out of it, to this element. From then on the page inside has no right to the focus, however often it asks. */
  left(frame: Frame, to: HTMLElement) {
    frame.isInside = frame.isOpen = false;
    this.#last = to;
    this.#send();
  }
  /** A press on a shut frame is one on the app's own page, so there is no doubt about it. */
  press(frame: Frame) {
    if (frame.iframe?.inert) this.enter(frame);
  }
  /** A site that could take the focus is shut as long as a press in it could not be told from one in the note. */
  #guard(now: number) {
    for (const frame of this.#all) this.#shut(frame, !frame.isInside && (frame.isCaught || (frame.isKnown && !frame.isPlayer && this.#permit.isUnclear(now))));
  }
  /** A press on a shut frame comes to the app. It can still take the focus by itself: WebView2 lets it, in spite of `inert`. */
  #shut(frame: Frame, isShut: boolean) {
    const { iframe } = frame;
    if (iframe && iframe.inert !== isShut) iframe.inert = isShut;
  }
  #send() {
    this.#owed = this.#last;
    this.#last?.focus({ preventScroll: true });
  }
  #listen() {
    const way = new AbortController();
    const more = { capture: true, signal: way.signal };
    const over = (event: Event) => {
      for (const frame of this.#all) if (!frame.box.contains(event.target as Node)) frame.isOpen = false;
    };
    const drag = (event: Event) => {
      const isOver = event.type === "dragenter" || event.type === "dragover";
      for (const frame of this.#all) {
        frame.isOpen = false;
        frame.isUnder = isOver && frame.box.contains(event.target as Node);
      }
    };
    document.addEventListener("pointerover", over, more);
    for (const name of ["dragstart", "dragenter", "dragover", "drop", "dragend"]) document.addEventListener(name, drag, more);
    document.addEventListener("dragleave", (event) => !event.relatedTarget && drag(event), more);
    // At once, not at the next look: a page that takes the focus must not get the next letters.
    addEventListener("blur", () => setTimeout(this.#look), more);
    addEventListener("window-wanted", (event) => this.#want((event as CustomEvent<string>).detail), more);
    for (const name of ["keydown", "pointerdown"]) {
      addEventListener(name, (event) => {
        if (!event.isTrusted) return;
        this.#permit.own(name === "keydown", performance.now());
        this.#guard(performance.now());
      }, more);
    }
    const pace = setInterval(this.#look, PACE);
    return () => {
      clearInterval(pace);
      way.abort();
    };
  }
  #look = () => {
    const active = document.activeElement as HTMLElement | null;
    const inside = [...this.#all].find(({ iframe }) => iframe && iframe === active);
    if (!document.hasFocus()) {
      for (const frame of this.#all) frame.isOpen = false;
      if (inside?.isInside) this.#away ??= { frame: inside, since: performance.now() };
      return;
    }
    const now = performance.now();
    this.#permit.look(navigator.userActivation?.isActive ?? false, now);
    const back = this.#away;
    this.#away = undefined;
    // The way out of a page that keeps every key: leave the window and come back.
    if (back && back.frame === inside && now - back.since >= AWAY) return inside.leave();
    for (const frame of this.#all) if (frame !== inside) frame.isInside = false;
    if (!inside) {
      this.#since = undefined;
      if (active && active !== document.body && active.localName !== "iframe") [this.#last, this.#owed] = [active, undefined];
      else if (this.#owed?.isConnected) this.#owed.focus({ preventScroll: true });
    } else if (!inside.isInside) {
      if (this.#asked === inside || (inside.isOpen && !inside.iframe?.inert && this.#permit.mayEnter(now))) {
        inside.isInside = inside.isKnown = true;
        this.#owed = undefined;
        this.#permit.enter();
      } else if (now - (this.#since ??= now) < MOMENT) setTimeout(this.#look, MOMENT);
      else {
        // Once may be an accident. Who does it again wants the keyboard, and only without its page it cannot have it.
        if (inside.isCaught) inside.close();
        inside.isCaught = true;
        if (this.#last?.isConnected) this.#send();
        // Nothing to give it back to: to the selected block, never to nothing.
        else inside.leave();
      }
    }
    if (inside?.isInside) this.#since = undefined;
    this.#guard(now);
    this.#asked = undefined;
  };
  /** Rust has held back a window. It does not know which frame wanted it. */
  #want(address: string) {
    this.#look();
    const all = [...this.#all];
    const frame = all.find((item) => item.isInside) ?? all.find((item) => item.isOpen) ?? (all.length === 1 ? all[0] : undefined);
    if (!frame) return;
    if (frame.isInside && this.#permit.take(performance.now())) void openAddress(address);
    // The first one stays until it is answered: nothing changes under the pointer that is on its way to "Open".
    else frame.wanted ??= address;
  }
}
export const frames = new Frames();
