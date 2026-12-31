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

export type Motion = "default" | "faster" | "none";

/** Copying a longer page would delay the click it answers: then only the new page moves. In elements. */
export const MOST_COPIED = 1_500;
/** Never one with a website, a video or a sound in it: the copy would load it a second time (EDITOR §2.4). */
export const mayCopy = (page: Element) => page.getElementsByTagName("*").length <= MOST_COPIED && !page.querySelector("iframe, video, audio");

/** docs/research/2026-12-31-page-transitions.md has the reasons. In px and ms. */
const SPEEDS = { default: { duration: 500, distance: 56, away: 24 }, faster: { duration: 320, distance: 40, away: 12 } };

/**
 * One movement for both pages, on one clock: the old one fades out in the first quarter and gives way a little, the new
 * one fades in as that ends, so that two texts are never readable at once, and comes to rest without a bounce.
 * `isBack`: the other way round.
 * `now`: where the old page stands, when it had not come to rest itself.
 */
export function change(motion: Exclude<Motion, "none">, isBack: boolean, easing: string, now = { opacity: "1", transform: "none" }) {
  const { duration, distance, away } = SPEEDS[motion];
  const side = isBack ? -1 : 1;
  return {
    duration,
    out: [{ opacity: now.opacity }, { transform: now.transform, offset: 0, easing }, { opacity: 0, offset: 0.26 }, { opacity: 0, transform: `translateX(${-side * away}px)` }] satisfies Keyframe[],
    in: [{ opacity: 0, transform: `translateX(${side * distance}px)`, easing }, { opacity: 0, offset: 0.16, easing: "linear" }, { opacity: 1, offset: 0.5 }, { opacity: 1, transform: "none" }] satisfies Keyframe[],
  };
}
