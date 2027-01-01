// SPDX-License-Identifier: AGPL-3.0-only
// Cuts the four character sheets (four poses in a row, transparent background) into one picture per pose. Needs ffmpeg.
// Run: node tools/characters/cut.mjs <folder of the sheets> [<folder for the WebP files>]
// Further drawings of the loops come from <folder>/frames (edited sheets on white): each is the first picture with one
// box (POSES below) taken from the edited sheet, so that nothing outside it can flicker.
// Writes apps/desktop/static/characters/*.webp (what the app ships) and <folder>/cut/*.png (full size, not committed).
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, statSync } from "node:fs";
import { join, resolve } from "node:path";

const SHEETS = {
  "fox-sheet-1.png": ["fox-hello", "fox-asleep", "fox-joy", "fox-search"],
  "fox-sheet-2.png": ["fox-writing", "fox-bin", "fox-found", "fox-yawn"],
  "tile-sheet-1.png": ["tile-hello", "tile-asleep", "tile-joy", "tile-search"],
  "tile-sheet-2.png": ["tile-waiting", "tile-offline", "tile-reading", "tile-pointing"],
};
/** The longer side of what the app ships. */
const LONGEST = 480;
const QUALITY = "76";
/** Less alpha than this is the background remover's noise. */
const SEEN = 16;

assert(process.argv[2], "the folder of the sheets is missing");
const from = resolve(process.argv[2]);
const shipped = resolve(process.argv[3] ?? join(import.meta.dirname, "../../apps/desktop/static/characters"));
const full = join(from, "cut");
for (const folder of [shipped, full]) mkdirSync(folder, { recursive: true });
const ffmpeg = (args, options) => execFileSync("ffmpeg", ["-v", "error", "-y", ...args], { maxBuffer: 1 << 26, ...options });

/**
 * What is mended and what moves, pose by pose. Every box is [left, top, right, bottom] in parts of the picture.
 * - frames: the edited sheets that further drawings come from, and box: the only part taken from them.
 * - clear: white ground left inside the figure; from the see-through pixels outwards, what is lighter than `over` goes.
 * - fill: white parts of the figure that the background remover made see-through (pencil): enclosed holes are filled.
 * - off: not shipped until redrawn.
 */
const MID = "fox-sheet-1-frame-mid.png";
const SECOND = "fox-sheet-2-frame-2.png";
const TILES = "tile-sheet-2-frame-2.png";
const POSES = {
  "fox-hello": { frames: [MID, "fox-sheet-1-frame-tail-up.png", "fox-sheet-1-frame-tail-low-blink.png"], box: [0.565, 0.27, 1, 1], fill: [0.54, 0.15, 0.75, 0.39] }, // the tail; no blink
  "fox-asleep": { off: true },
  "fox-joy": { off: true },
  "fox-search": { clear: [0.1, 0.52, 0.42, 0.76], over: 240, fill: [0.48, 0.04, 0.65, 0.37] },
    "fox-bin": { frames: [SECOND], box: [0, 0, 1, 0.4] }, // what looks out of the bin
  "fox-found": { fill: [0.56, 0.11, 0.79, 0.34] }, // still: a box around the sheet leaves a stray line
  "fox-yawn": { clear: [0.6, 0.76, 0.76, 0.95], over: 238, fill: [0.4, 0.48, 0.59, 0.71] },
  "tile-asleep": { clear: [0.13, 0.76, 0.28, 0.9], over: 190 },
  "tile-joy": { frames: ["tile-sheet-1-frame-2.png"], box: [0.15, 0, 0.85, 0.19] }, // the confetti
  "tile-waiting": { frames: [TILES, "tile-sheet-2-frame-3.png"], box: [0, 0, 1, 0.385] }, // the juggled tiles
  "tile-offline": { frames: [TILES], box: [0.76, 0.08, 1, 0.38] }, // the plug
  "tile-reading": { frames: [TILES], box: [0.18, 0.38, 0.82, 0.75] }, // the page
  "tile-pointing": { frames: [TILES], box: [0.69, 0.08, 1, 0.52] }, // the arm
};

/** Calls back with every pixel of a box. */
function within([left, top, right, bottom], w, h, run) {
  for (let y = Math.round(top * h); y < Math.round(bottom * h); y++) for (let x = Math.round(left * w); x < Math.round(right * w); x++) run(y * w + x, x, y);
}

/** The two mends of a first picture, see POSES. */
function mend(still, w, h, { clear, over, fill }) {
  if (clear) {
    const inside = new Set();
    within(clear, w, h, (i) => inside.add(i));
    const todo = [...inside].filter((i) => still[i * 4 + 3] < SEEN);
    for (const i of todo) still.fill(0, i * 4, i * 4 + 4);
    while (todo.length) {
      const i = todo.pop();
      for (const next of [i - 1, i + 1, i - w, i + w]) {
        // A soft edge goes too; solid pixels only when they are lighter than the paper.
        if (!inside.has(next) || still[next * 4 + 3] === 0 || (still[next * 4 + 3] >= 250 && Math.min(still[next * 4], still[next * 4 + 1], still[next * 4 + 2]) <= over)) continue;
        still.fill(0, next * 4, next * 4 + 4);
        todo.push(next);
      }
    }
  }
  if (fill) {
    const holes = Buffer.alloc(w * h * 4);
    const edge = new Set();
    const [x0, y0, x1, y1] = [Math.round(fill[0] * w), Math.round(fill[1] * h), Math.round(fill[2] * w), Math.round(fill[3] * h)];
    within(fill, w, h, (i, x, y) => {
      if (still[i * 4 + 3] >= 200) return;
      holes[i * 4 + 3] = 255;
      if (x === x0 || x === x1 - 1 || y === y0 || y === y1 - 1) edge.add(i);
    });
    for (const { at } of pieces(holes, w, h)) {
      if (at.some((i) => edge.has(i))) continue; // it reaches out of the box: the ground
      for (const i of at) {
        for (let c = 0; c < 3; c++) still[i * 4 + c] = (still[i * 4 + c] * still[i * 4 + 3] + 235 * (255 - still[i * 4 + 3])) / 255; // the paper's white
        still[i * 4 + 3] = 255;
      }
    }
  }
}

/** An edited sheet, stretched to the size of the sheet that it was made from. */
const edited = new Map();
function editedSheet(file, width, height) {
  if (!edited.has(file)) edited.set(file, ffmpeg(["-i", join(from, "frames", file), "-vf", `scale=${width}:${height}:flags=lanczos`, "-f", "rawvideo", "-pix_fmt", "rgba", "-"]));
  return edited.get(file);
}

/** A colour channel of a pixel as it looks on white paper. */
const onWhite = (rgba, i, c) => (rgba[i * 4 + c] * rgba[i * 4 + 3] + 255 * (255 - rgba[i * 4 + 3])) / 255;

/**
 * The frame for the window of the first picture `still` (w x h), whose top left corner is at x0, y0 of the sheet:
 * registered by whole pixels, its white ground removed, and laid over the first picture inside the pose's box.
 */
function frame(still, w, h, x0, y0, sheet, width, height, box) {
  const window = (dx, dy) => {
    const out = Buffer.alloc(w * h * 4, 255);
    for (let y = 0; y < h; y++) {
      const sy = y + y0 + dy, left = Math.max(0, -(x0 + dx)), right = Math.min(w, width - x0 - dx);
      if (sy >= 0 && sy < height) sheet.copy(out, (y * w + left) * 4, (sy * width + x0 + dx + left) * 4, (sy * width + x0 + dx + right) * 4);
    }
    return out;
  };
  // Where the two agree best: the difference is capped, so that the parts that did change count little.
  let best = [Infinity, 0, 0];
  for (let dy = -16; dy <= 16; dy++)
    for (let dx = -16; dx <= 16; dx++) {
      let sum = 0;
      for (let y = 0; y < h; y += 3)
        for (let x = 0; x < w; x += 3) {
          const sx = x + x0 + dx, sy = y + y0 + dy;
          const there = sx >= 0 && sy >= 0 && sx < width && sy < height ? sheet[(sy * width + sx) * 4 + 2] : 255;
          sum += Math.min(60, Math.abs(onWhite(still, y * w + x, 2) - there));
        }
      if (sum < best[0]) best = [sum, dx, dy];
    }
  const [, dx, dy] = best;
  const pixels = window(dx, dy);

  // The ground: white and what is nearly white, reached from the border (every shape has a black outline that stops it),
  // and the larger holes that the first picture has (between legs, inside a loop of cable).
  const least = (i) => Math.min(pixels[i * 4], pixels[i * 4 + 1], pixels[i * 4 + 2]);
  const ground = new Uint8Array(w * h);
  const take = (over, belongs) => {
    const white = Buffer.alloc(w * h * 4);
    for (let i = 0; i < w * h; i++) if (least(i) > over) white[i * 4 + 3] = 255;
    for (const part of pieces(white, w, h)) if (belongs(part)) for (const i of part.at) ground[i] = 1;
  };
  take(215, ({ left, top, right, bottom }) => left === 0 || top === 0 || right === w || bottom === h);
  take(247, ({ at }) => at.length > 150 && at.filter((i) => still[i * 4 + 3] < SEEN && least(i) > 250).length > at.length / 2);
  // The edge: every outline is near black, so what is lighter next to the ground is white showing through.
  const clear = Buffer.from(pixels);
  for (let i = 0; i < w * h; i++) {
    if (ground[i]) { clear.fill(0, i * 4, i * 4 + 4); continue; }
    const x = i % w, y = Math.floor(i / w);
    let edge = false;
    for (let ey = -2; ey <= 2; ey++) for (let ex = -2; ex <= 2; ex++) edge ||= !!ground[(y + ey) * w + x + ex] && x + ex >= 0 && x + ex < w && y + ey >= 0 && y + ey < h;
    if (!edge) continue;
    const alpha = Math.min(1, (255 - Math.min(pixels[i * 4], pixels[i * 4 + 1], pixels[i * 4 + 2])) / 215);
    for (let c = 0; c < 3; c++) clear[i * 4 + c] = Math.max(0, (pixels[i * 4 + c] - 255 * (1 - alpha)) / (alpha || 1));
    clear[i * 4 + 3] = alpha < 0.1 ? 0 : Math.round(alpha * 255);
  }

  // Specks of the white ground that were a little darker than it.
  for (const { at } of pieces(clear, w, h)) if (at.length < 60) for (const i of at) clear.fill(0, i * 4, i * 4 + 4);

  // What reaches the border belongs to a neighbour: the margin keeps this figure away from it.
  for (const { at } of pieces(clear, w, h)) if (at.some((i) => i < w || i >= w * (h - 1) || i % w === 0 || i % w === w - 1)) for (const i of at) clear.fill(0, i * 4, i * 4 + 4);

  const out = Buffer.from(still);
  within(box, w, h, (i) => clear.copy(out, i * 4, i * 4, i * 4 + 4));
  return { out, dx, dy };
}

/** The connected pieces of what is seen, each with its pixels and its box. */
function pieces(pixels, width, height) {
  const done = new Uint8Array(width * height);
  const found = [];
  for (let start = 0; start < done.length; start++) {
    if (done[start] || pixels[start * 4 + 3] < SEEN) continue;
    const part = { at: [start], left: width, top: height, right: 0, bottom: 0 };
    done[start] = 1;
    for (let n = 0; n < part.at.length; n++) {
      const [x, y] = [part.at[n] % width, Math.floor(part.at[n] / width)];
      part.left = Math.min(part.left, x);
      part.top = Math.min(part.top, y);
      part.right = Math.max(part.right, x + 1);
      part.bottom = Math.max(part.bottom, y + 1);
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          const [nx, ny] = [x + dx, y + dy];
          const next = ny * width + nx;
          if (nx < 0 || ny < 0 || nx >= width || ny >= height || done[next] || pixels[next * 4 + 3] < SEEN) continue;
          done[next] = 1;
          part.at.push(next);
        }
    }
    found.push(part);
  }
  return found;
}

for (const [sheet, names] of Object.entries(SHEETS)) {
  const path = join(from, sheet);
  const header = execFileSync("ffprobe", ["-v", "error", "-show_entries", "stream=width,height", "-of", "csv=p=0", path], { encoding: "utf8" });
  const [width, height] = header.trim().split(",").map(Number);
  const pixels = ffmpeg(["-i", path, "-f", "rawvideo", "-pix_fmt", "rgba", "-"]);
  const parts = pieces(pixels, width, height);
  // The four largest pieces are the four figures; a "z", confetti or a juggled tile goes with the figure nearest to it.
  // (Not by columns: a raised hand reaches over the neighbour, so no empty column lies between some figures.)
  const figures = parts.toSorted((a, b) => b.at.length - a.at.length).slice(0, 4).sort((a, b) => a.left - b.left);
  figures.forEach((figure, index) => {
    assert(Math.abs((figure.left + figure.right) / 2 - ((index + 0.5) * width) / 4) < width / 8, `${sheet}: figure ${index + 1} is not in its quarter`);
    figure.own = [figure];
  });
  const apart = (a, b) => Math.hypot(Math.max(0, a.left - b.right, b.left - a.right), Math.max(0, a.top - b.bottom, b.top - a.bottom));
  for (const part of parts) if (!part.own) figures.reduce((best, figure) => (apart(part, figure) < apart(part, best) ? figure : best)).own.push(part);

  names.forEach((name, index) => {
    const { own } = figures[index];
    const [left, top] = ["left", "top"].map((side) => Math.min(...own.map((part) => part[side])));
    const [right, bottom] = ["right", "bottom"].map((side) => Math.max(...own.map((part) => part[side])));
    const margin = Math.round(Math.max(right - left, bottom - top) * 0.04);
    const [w, h] = [right - left + 2 * margin, bottom - top + 2 * margin];
    // Only this figure's pixels, on an empty ground: the margin never shows a neighbour.
    const alone = Buffer.alloc(w * h * 4);
    for (const { at } of own)
      for (const i of at) pixels.copy(alone, ((Math.floor(i / width) - top + margin) * w + (i % width) - left + margin) * 4, i * 4, i * 4 + 4);
    const raw = ["-f", "rawvideo", "-pix_fmt", "rgba", "-s", `${w}x${h}`, "-i", "-"];
    const scale = Math.min(1, LONGEST / Math.max(w, h));
    const size = [Math.round(w * scale), Math.round(h * scale)];
    const webp = join(shipped, `${name}.webp`);
    const encode = (input, file) => ffmpeg([...raw, "-vf", `scale=${size.join(":")}:flags=lanczos`, "-frames:v", "1", "-c:v", "libwebp", "-quality", QUALITY, "-compression_level", "6", file], { input });
    const pose = POSES[name] ?? {};
    mend(alone, w, h, pose);
    ffmpeg([...raw, "-frames:v", "1", join(full, `${name}.png`)], { input: alone });
    if (pose.off) return;
    encode(alone, webp);
    console.log(`${name}: ${w}x${h} -> ${size.join("x")}, ${statSync(webp).size} bytes`);
    (pose.frames ?? []).forEach((file, n) => {
      const made = frame(alone, w, h, left - margin, top - margin, editedSheet(file, width, height), width, height, pose.box);
      const also = join(shipped, `${name}-${n + 2}.webp`);
      encode(made.out, also);
      console.log(`  ${name}-${n + 2}: offset ${made.dx},${made.dy}, ${statSync(also).size} bytes`);
    });
  });
}
