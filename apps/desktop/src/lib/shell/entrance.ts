/** Another page is one with another address; an exam and a missed lesson are pages too, a tab of a page is not. */
export const pageOf = ({ pathname, searchParams }: URL) => [pathname, searchParams.get("exam"), searchParams.get("record")].join();

/** Changing pages faster than this must feel instant. */
const RAPID = 250;

/** Whether the new content of the page area may come in moving, asked once for every navigation. */
export class Entrance {
  #last = -Infinity;
  /** `isKeyboard`: what the keyboard starts is repeated all day, so it never waits for a movement. */
  may(from: URL | undefined, to: URL | undefined, now: number, isKeyboard: boolean) {
    const isRapid = now - this.#last < RAPID;
    this.#last = now;
    return !!from && !!to && pageOf(from) !== pageOf(to) && !isRapid && !isKeyboard;
  }
}
