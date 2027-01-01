// A website or an online video in the note (EDITOR_SCHEMA §2.2, EDITOR §2.4). For now it is always a card: nothing is asked of the site.
import { safeLink } from "./paste.ts";

export type Embed = { href: string; host: string; title: string; isVideo: boolean };

const VIDEO: [host: RegExp, path: RegExp][] = [
  [/^(www\.|m\.)?youtube\.com$/, /^\/(shorts|live|embed)\/[\w-]{11}\/?$/],
  [/^youtu\.be$/, /^\/[\w-]{11}\/?$/],
  [/^(www\.)?youtube-nocookie\.com$/, /^\/embed\/[\w-]{11}\/?$/],
  [/^(www\.|m\.)?vimeo\.com$/, /^\/\d+(\/[a-z\d]+)?\/?$/i],
  [/^player\.vimeo\.com$/, /^\/video\/\d+\/?$/],
];
function isVideo({ host, pathname, searchParams }: URL): boolean {
  if (/^(www\.|m\.)?youtube\.com$/.test(host) && pathname === "/watch") return /^[\w-]{11}$/.test(searchParams.get("v") ?? "");
  return VIDEO.some(([site, path]) => site.test(host) && path.test(pathname));
}
/** Not in the middle of a character. */
export const cut = (text: string, most: number) => (text.length <= most ? text : text.slice(0, most).replace(/[\ud800-\udbff]$/, ""));
/** Control characters, and those that turn the direction of what follows: a title must not dress up as another address. */
const HIDDEN = /[\p{Cc}\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/gu;

/** What to show of the stored values. Undefined: the address cannot be used; the stored one stays as it is. */
export function embedOf({ url, title }: Record<string, unknown>): Embed | undefined {
  const href = typeof url === "string" && /^https:/i.test(url.trim()) ? safeLink(url) : null;
  if (!href) return;
  const site = new URL(href);
  const name = typeof title === "string" ? cut(title, 300).replace(HIDDEN, " ").trim() : "";
  // The host is read from the address each time, so that it cannot lie.
  return { href, host: site.host, title: name || site.host, isVideo: isVideo(site) };
}
/** One line under a picture. */
export const captionOf = (value: unknown) => (typeof value === "string" ? cut(value, 500).replace(/\s*[\r\n]+\s*/g, " ").trim() : "");

/** The address of the link in the text that was clicked to open it: with Ctrl, or Cmd on a Mac. A plain click puts the caret there. */
export function clickedAddress(event: MouseEvent, isMac: boolean): string | null {
  const link = event.type === "click" && event.button === 0 && (isMac ? event.metaKey : event.ctrlKey) ? (event.target as Element).closest("a[href]:not(.link)") : null;
  return link && safeLink(link.getAttribute("href"));
}
