import type { Snippet } from "svelte";
import { SvelteSet } from "svelte/reactivity";
import type { CommandError } from "../bindings/CommandError";
import type { Today } from "../bindings/Today";

/** docs/DESIGN_SYSTEM.md §6.2; the media queries repeat the breakpoints. */
const INSPECTOR_DOCKS = 1180;
const SIDEBAR_DOCKS = 860;
export const SIDEBAR = { min: 220, max: 360 };

/** On this computer only, never synced. */
export const remembered = (key: string) => localStorage.getItem(`shell.${key}`);
export const remember = (key: string, value: string) => localStorage.setItem(`shell.${key}`, value);

/** What the frame shows: both side panels, the inspector's content and the way back and forward. */
class Shell {
  width = $state(innerWidth);
  /** The window is in the tray: nothing asks for anything (`load`). */
  isHidden = $state(false);
  /** Today's answer, asked for once for the whole window (Frame.svelte). */
  day = $state.raw<{ readonly data?: Today; readonly error?: CommandError }>({});
  /** What the page puts into the inspector (see Details.svelte). Without it there is no inspector. */
  details = $state.raw<Snippet>();
  /** What a page puts into the title bar (PageBar.svelte): where it is, in place of the search field, and its state at the right. */
  bar = $state.raw<{ place: Snippet; state: Snippet }>();
  #sidebarDocked = $state(remembered("sidebar") !== "no");
  #inspectorDocked = $state(remembered("inspector") !== "no");
  /** An overlay belongs to a narrow window only, and starts closed. */
  #overlay = $state<"sidebar" | "inspector">();
  #sidebarWidth = $state(Number(remembered("sidebarWidth")) || undefined);
  /** The place in the history, and the last one: they decide whether back and forward lead anywhere. */
  #at = $state(0);
  #last = $state(0);
  #scrolled: number[] = [];
  /** "N more" was chosen: the subject list stays unfolded until the app is closed. */
  unfolded = $state(false);

  /** The command palette is open. */
  palette = $state(false);
  /** The subjects and pages whose pages the sidebar shows. */
  tree = new SvelteSet<string>(JSON.parse(remembered("tree") ?? "[]"));
  setOpen(id: string, isOpen: boolean) {
    if (isOpen) this.tree.add(id);
    else this.tree.delete(id);
    remember("tree", JSON.stringify([...this.tree]));
  }

  sidebarFloats = $derived(this.width < SIDEBAR_DOCKS);
  inspectorFloats = $derived(this.width < INSPECTOR_DOCKS);
  sidebarOpen = $derived(this.sidebarFloats ? this.#overlay === "sidebar" : this.#sidebarDocked);
  inspectorOpen = $derived(!!this.details && (this.inspectorFloats ? this.#overlay === "inspector" : this.#inspectorDocked));
  sidebarWidth = $derived(this.#sidebarWidth ?? (this.inspectorFloats ? 226 : 252));
  overlay = $derived<"sidebar" | "inspector" | undefined>(
    this.sidebarFloats && this.sidebarOpen ? "sidebar" : this.inspectorFloats && this.inspectorOpen ? "inspector" : undefined,
  );
  canGoBack = $derived(this.#at > 0);
  canGoForward = $derived(this.#at < this.#last);

  toggleSidebar() {
    if (this.sidebarFloats) this.#overlay = this.sidebarOpen ? undefined : "sidebar";
    else {
      this.#sidebarDocked = !this.#sidebarDocked;
      remember("sidebar", this.#sidebarDocked ? "yes" : "no");
    }
  }
  toggleInspector() {
    if (!this.details) return;
    if (this.inspectorFloats) this.#overlay = this.inspectorOpen ? undefined : "inspector";
    else {
      this.#inspectorDocked = !this.#inspectorDocked;
      remember("inspector", this.#inspectorDocked ? "yes" : "no");
    }
  }
  closeOverlay() {
    this.#overlay = undefined;
  }
  /** Without a width: back to the default of the window's size. */
  resizeSidebar(width?: number) {
    this.#sidebarWidth = width && Math.min(SIDEBAR.max, Math.max(SIDEBAR.min, Math.round(width)));
    remember("sidebarWidth", String(this.#sidebarWidth ?? ""));
  }

  leaving(scrollTop: number) {
    this.#scrolled[this.#at] = scrollTop;
  }
  /** `delta`: a step through the history; without it, a new entry. Returns where to scroll. */
  arrived(delta?: number) {
    if (delta === undefined) {
      this.#last = ++this.#at;
      this.#scrolled.length = this.#at;
    } else this.#at = Math.max(0, this.#at + delta);
    this.#last = Math.max(this.#last, this.#at);
    return this.#scrolled[this.#at] ?? 0;
  }
}
export const shell = new Shell();
