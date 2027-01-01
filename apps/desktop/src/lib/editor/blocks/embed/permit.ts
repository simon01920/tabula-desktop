/** How long the web view tells of a press (Chromium). */
const REPORTED = 5_000;
/** A window belongs to a press that is not older. */
const FRESH = 1_000;

/**
 * Whether a website may open a window in the browser. The web view tells of a mouse press or key in any frame
 * (`navigator.userActivation`), and a window that opens uses it up: so one for each press. Where presses in a frame are not reported: one for
 * each time that the student enters the frame.
 */
export class Permit {
  #pressed = -Infinity;
  /** The press of the last window may still be reported for a moment. */
  #isSpent = false;
  #hasEntry = false;
  /** When the web view last told of a press, wherever it was. */
  #reported = -Infinity;
  #own = { isKey: false, now: -Infinity };
  /** The press that is still reported has already brought the focus into a frame. */
  #isUsed = false;
  #seesPresses: boolean;
  constructor(seesPresses: boolean) {
    this.#seesPresses = seesPresses;
  }
  enter() {
    this.#hasEntry = this.#isUsed = true;
  }
  look(isActive: boolean, now: number) {
    if (isActive) this.#reported = now;
    if (!isActive) this.#isSpent = this.#isUsed = false;
    else if (!this.#isSpent) this.#pressed = now;
  }
  /** The student pressed a key or a button in the app's own page. */
  own(isKey: boolean, now: number) {
    this.#own = { isKey, now };
    this.#isUsed = false;
  }
  /**
   * Whether the focus that has just gone into a frame, with the pointer over it, was brought there by a press. A press in the app's own page
   * is reported for some seconds too, and cannot be told from one in the frame. So never while the student types.
   */
  mayEnter(now: number): boolean {
    if (!this.#seesPresses) return true;
    return !this.#isUsed && this.isReported(now) && now - this.#own.now > (this.#own.isKey ? FRESH : 0);
  }
  /** A press in the app's own page may still be reported. */
  isUnclear(now: number): boolean {
    return now - this.#own.now <= REPORTED;
  }
  isReported(now: number): boolean {
    return now - this.#reported <= FRESH;
  }
  /** Takes it. */
  take(now: number): boolean {
    const may = this.#seesPresses ? now - this.#pressed <= FRESH : this.#hasEntry;
    if (may) [this.#pressed, this.#isSpent, this.#hasEntry] = [-Infinity, true, false];
    return may;
  }
}
