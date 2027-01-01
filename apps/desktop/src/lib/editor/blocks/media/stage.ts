// The movement of media (DESIGN_SYSTEM §3.5) and what else needs a window. WAAPI is not stopped by the rule of launch.css, so every
// call here asks motionNow().
import { flushSync } from "svelte";
import { motionNow } from "../../../shell/motion.svelte";
import { kindOfFile, MOST_PIXELS, pixelsOf } from "./logic.ts";
import type { Group, Job, Stage } from "./uploads.svelte.ts";

const MOVE = "cubic-bezier(0.2, 0.08, 0.2, 1)";
export const DRAWER = "cubic-bezier(0.32, 0.72, 0, 1)";
const landing = () => ({ default: 500, faster: 320, none: 0 })[motionNow()];

/** A width that changes by itself (a size from the menu, the catch at a quarter) is gone through, not jumped over. */
export function glide(frame: HTMLElement, run: () => void, duration: number, easing: string) {
  const from = frame.offsetWidth;
  run();
  flushSync();
  const to = frame.offsetWidth;
  if (from !== to && motionNow() !== "none") frame.animate([{ width: `${from}px` }, { width: `${to}px` }], { duration, easing });
}

/** The shape of a picture the page has in its hands. None: it stays a card until Rust has looked at it. */
async function measure(job: Job) {
  const { file, name, size } = job.source;
  if (!file || kindOfFile(name) !== "picture" || /\.(hei[cf]|tiff?)$/i.test(name) || size > 200 * 1024 ** 2) return;
  const isVector = /\.svg$/i.test(name);
  // From the head of the file, before anything is unpacked: 100 megapixels are 400 MB of memory.
  const pixels = isVector ? undefined : pixelsOf(new Uint8Array(await file.slice(0, 1024 ** 2).arrayBuffer()));
  if (isVector ? size > 10 * 1024 ** 2 : !pixels || pixels > MOST_PIXELS) return;
  const url = URL.createObjectURL(file);
  const image = new Image();
  image.src = url;
  try {
    // Of a turned photo this is the shape as it is shown.
    await image.decode();
    job.dims = [image.naturalWidth, image.naturalHeight];
    job.preview = url;
  } catch {
    URL.revokeObjectURL(url);
  }
}

export const stage = (know: Stage["know"]): Stage => ({
  know,
  measure,
  move(view, run) {
    const duration = landing();
    if (!duration) return run();
    const tops = new Map([...view.dom.children].map((node) => [node, node.getBoundingClientRect().top]));
    run();
    for (const node of view.dom.children) {
      const was = tops.get(node);
      const by = was === undefined ? 0 : was - node.getBoundingClientRect().top;
      if (by) node.animate([{ translate: `0 ${by}px` }, { translate: "0 0" }], { duration, easing: MOVE, composite: "add" });
    }
  },
  /** A dropped picture grows out of what hung under the pointer; everything else comes down 14 px. Goes on where the place was. */
  land(element: HTMLElement, group: Group) {
    const duration = landing();
    group.since ||= performance.now();
    const past = performance.now() - group.since;
    if (!duration || past >= duration) return;
    const picture = group.from && element.querySelector<HTMLElement>(".frame:has(img)");
    let first: Keyframe = { opacity: 0, translate: "0 -14px" };
    if (picture) {
      const box = picture.getBoundingClientRect();
      first = { opacity: 0.92, translate: `${group.from!.x - box.left - box.width / 2}px ${group.from!.y - box.top - box.height / 2}px`, scale: `${Math.min(1, 160 / box.width)}` };
    }
    const movement = (picture ?? element).animate([first, { opacity: 1, translate: "0 0", scale: "1" }], { duration, easing: MOVE });
    movement.currentTime = past;
    if (!picture) return;
    // The whole block lies on top for as long: each block is a stacking context of its own (media.css). A class, which the node
    // view and the placeholder keep from the editor's observer.
    element.classList.add("aloft");
    movement.onfinish = movement.oncancel = () => element.classList.remove("aloft");
  },
});
