// How much moves: the choice in the settings, but the system's wish for less motion wins. Written to the root element,
// where one rule of static/launch.css stops everything; scripts ask motionNow(). Nothing else reads the media query.
import type { Motion } from "./entrance";
import { remember, remembered } from "./shell.svelte";

const query = matchMedia("(prefers-reduced-motion: reduce)");
let asksForLess = $state(query.matches);
let chosen = $state<Motion>((["faster", "none"] as const).find((value) => value === remembered("motion")) ?? "default");

/** What the system asks for, whatever is chosen. */
export const systemAsksForLess = () => asksForLess;
export const getMotion = () => chosen;
export const motionNow = (): Motion => (asksForLess ? "none" : chosen);

const apply = () => (document.documentElement.dataset.motion = motionNow());
query.addEventListener("change", () => {
  asksForLess = query.matches;
  apply();
});
apply();

export function setMotion(next: Motion) {
  chosen = next;
  remember("motion", next);
  apply();
}
