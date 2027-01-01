// A website or an online video in the note: what its stored values and its address say (EDITOR_SCHEMA §2.2, EDITOR §2.4).
import { safeLink } from "./paste.ts";

/** A known video site: its player, and the address where it says what the video is called. */
export type Player = { src: string; about: string };
export type Embed = { href: string; host: string; /** The path, to read. */ path: string; title: string; player?: Player; /** In the student's own network: never framed. */ isLocal: boolean };

/** "90", "90s", "1m30s". */
function secondsOf(time: string | null): number {
  const [, hours, minutes, seconds] = /^(?:(\d{1,2})h)?(?:(\d{1,4})m)?(?:(\d{1,6})s?)?$/.exec(time ?? "") ?? [];
  return Number(hours ?? 0) * 3600 + Number(minutes ?? 0) * 60 + Number(seconds ?? 0);
}
function youtube(id: string | null | undefined, { searchParams }: URL): Player | undefined {
  if (!/^[\w-]{11}$/.test(id ?? "")) return;
  const start = secondsOf(searchParams.get("t") ?? searchParams.get("start"));
  return { src: `https://www.youtube-nocookie.com/embed/${id}${start ? `?start=${start}` : ""}`, about: `https://www.youtube.com/oembed?format=json&url=${encodeURIComponent(`https://www.youtube.com/watch?v=${id}`)}` };
}
function vimeo(id: string, hash: string | null | undefined): Player | undefined {
  if (hash && !/^[a-z\d]+$/i.test(hash)) return;
  return { src: `https://player.vimeo.com/video/${id}?dnt=1${hash ? `&h=${hash}` : ""}`, about: `https://vimeo.com/api/oembed.json?url=${encodeURIComponent(`https://vimeo.com/${id}${hash ? `/${hash}` : ""}`)}` };
}
/** The table of EDITOR §2.4: the address must fit exactly. */
function playerOf(site: URL): Player | undefined {
  const { host, pathname, searchParams } = site;
  const path = (form: RegExp) => form.exec(pathname);
  if (/^(www\.|m\.)?youtube\.com$/.test(host)) return youtube(path(/^\/watch\/?$/) ? searchParams.get("v") : path(/^\/(?:shorts|live|embed)\/([^/]+)\/?$/)?.[1], site);
  if (/^(www\.|m\.)?youtu\.be$/.test(host)) return youtube(path(/^\/([^/]+)\/?$/)?.[1], site);
  if (/^(www\.|m\.)?youtube-nocookie\.com$/.test(host)) return youtube(path(/^\/embed\/([^/]+)\/?$/)?.[1], site);
  const film = /^(www\.|m\.)?vimeo\.com$/.test(host) ? path(/^\/(\d+)(?:\/([^/]+))?\/?$/) : host === "player.vimeo.com" ? path(/^\/video\/(\d+)\/?$/) : null;
  return film ? vimeo(film[1], film[2] ?? searchParams.get("h")) : undefined;
}

/** As `is_public_v4` of embed.rs; one list of addresses tests both. */
function isPublic4(a: number, b: number): boolean {
  return !(a === 0 || a === 10 || a === 127 || a >= 224 || (a === 100 && b >= 64 && b < 128) || (a === 169 && b === 254) || (a === 172 && b >= 16 && b < 32) || (a === 192 && b === 168));
}
function isPublic6(text: string): boolean {
  const [start, end] = text.split("::").map((half) => (half ? half.split(":").map((part) => parseInt(part, 16)) : []));
  const parts = end ? [...start, ...new Array<number>(8 - start.length - end.length).fill(0), ...end] : start;
  const has = (...first: number[]) => first.every((part, index) => part === parts[index]);
  const inside = (high: number) => isPublic4(high >> 8, high & 255);
  if (has(0, 0, 0, 0, 0, 0) || has(0, 0, 0, 0, 0, 0xffff) || has(0x64, 0xff9b, 0, 0, 0, 0)) return inside(parts[6]);
  if (has(0x2002)) return inside(parts[1]);
  return (parts[0] & 0xe000) === 0x2000 && !has(0x2001, 0);
}
export function isLocal({ hostname }: URL): boolean {
  if (hostname.startsWith("[")) return !isPublic6(hostname.slice(1, -1));
  const ip = /^(\d+)\.(\d+)\.\d+\.\d+$/.exec(hostname);
  if (ip) return !isPublic4(Number(ip[1]), Number(ip[2]));
  const name = hostname.replace(/\.$/, "");
  return !name.includes(".") || /(^|\.)(localhost|local|internal|home\.arpa)$/.test(name);
}

/** What the student wrote, in the form that is stored. Null: not the address of a website. */
export function addressOf(text: string): string | null {
  const address = text.trim();
  const isWeb = /^https?:\/\//i.test(address);
  // "example.org:8443/a" has no scheme, "mailto:a@b.example" has one.
  if (/\s/.test(address) || (!isWeb && (/^[a-z][a-z\d+.-]*:(?!\d)/i.test(address) || !/^[^/?#@]*\.[^/?#@]/.test(address)))) return null;
  try {
    const url = new URL(isWeb ? address : `https://${address}`);
    url.protocol = "https:";
    return safeLink(url.href);
  } catch {
    return null;
  }
}

/** Not in the middle of a character. */
export const cut = (text: string, most: number) => (text.length <= most ? text : text.slice(0, most).replace(/[\ud800-\udbff]$/, ""));
/** Control characters, and those that turn the direction of what follows: a title must not dress up as another address. */
const HIDDEN = /[\p{Cc}\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/gu;

function readable(path: string): string {
  try {
    return decodeURI(path).replace(HIDDEN, " ").replace(/\/$/, "");
  } catch {
    return path;
  }
}

/** What to show of the stored values. Undefined: the address cannot be used; the stored one stays as it is. */
export function embedOf({ url, title }: Record<string, unknown>): Embed | undefined {
  const href = typeof url === "string" && /^https:/i.test(url.trim()) ? safeLink(url) : null;
  if (!href) return;
  const site = new URL(href);
  const name = typeof title === "string" ? cut(title, 300).replace(HIDDEN, " ").trim() : "";
  // The host is read from the address each time, so that it cannot lie.
  return { href, host: site.host, path: cut(readable(site.pathname), 300), title: name || site.host, player: playerOf(site), isLocal: isLocal(site) };
}
/** One line under a picture. */
export const captionOf = (value: unknown) => (typeof value === "string" ? cut(value, 500).replace(/\s*[\r\n]+\s*/g, " ").trim() : "");

/** The address of the link in the text that was clicked to open it: with Ctrl, or Cmd on a Mac. A plain click puts the caret there. */
export function clickedAddress(event: MouseEvent, isMac: boolean): string | null {
  const link = event.type === "click" && event.button === 0 && (isMac ? event.metaKey : event.ctrlKey) ? (event.target as Element).closest("a[href]:not(.link)") : null;
  return link && safeLink(link.getAttribute("href"));
}
