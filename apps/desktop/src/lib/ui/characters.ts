// The two characters (docs/DESIGN_SYSTEM.md §7.1): their pictures in static/characters, made by tools/characters/cut.mjs,
// and which of them each empty or waiting state shows.

/** Width and height of every picture, in its own pixels. */
export const pictures = {
  "fox-hello": [478, 480], "fox-search": [480, 397],
  "fox-writing": [480, 459], "fox-bin": [356, 480], "fox-found": [401, 480], "fox-yawn": [428, 480],
  "tile-hello": [480, 457], "tile-asleep": [480, 436], "tile-joy": [368, 480], "tile-search": [469, 480],
  "tile-waiting": [407, 480], "tile-offline": [480, 444], "tile-reading": [424, 480], "tile-pointing": [480, 417],
} as const;

type Name = keyof typeof pictures;
export type Shown = { [K in Name]: K extends `${infer C}-${infer P}` ? { character: C; pose: P } : never }[Name];

/**
 * Which poses are drawn as a loop (static/launch.css has the rhythm of each kind): its further drawings are `-2`, `-3`…
 * with the size of the first. The others are still pictures that move as a whole (Character.svelte); so are, until they
 * are redrawn, tile hello, search and asleep and fox search, writing, found and yawn. Fox asleep and joy are switched off.
 */
export const drawings = { two: 2, bin: 2, three: 3, hello: 4 } as const;
export const loops: Partial<Record<Name, keyof typeof drawings>> = {
  "fox-hello": "hello", "fox-bin": "bin",
  "tile-joy": "two", "tile-waiting": "three", "tile-offline": "two", "tile-reading": "two", "tile-pointing": "two",
};
/** The file names of a pose's drawings, the still one first. */
export const filesOf = (name: Name): string[] => {
  const loop = loops[name];
  return [name, ...Array.from({ length: loop ? drawings[loop] - 1 : 0 }, (_, i) => `${name}-${i + 2}`)];
};

/** The one table: the fox wherever a drawing of it fits; to switch a state back, change its line. */
export const states = {
  tasksNothing: { character: "tile", pose: "joy" },
  tasksNotFound: { character: "fox", pose: "search" },
  todayNoLessons: { character: "fox", pose: "yawn" },
  firstStart: { character: "fox", pose: "hello" },
  examsNone: { character: "tile", pose: "reading" },
  absencesNone: { character: "fox", pose: "hello" },
  // static/launch.js and app.html show these two by their file names: they are there before any module.
  launchSlow: { character: "tile", pose: "waiting" },
  launchOffline: { character: "tile", pose: "offline" },
  // Notes.
  noteEmpty: { character: "fox", pose: "writing" },
  subjectNoPages: { character: "fox", pose: "hello" },
  notesNone: { character: "fox", pose: "hello" },
  trashEmpty: { character: "fox", pose: "bin" },
  notesNotFound: { character: "fox", pose: "search" },
  pageFound: { character: "fox", pose: "found" },
  pageMissing: { character: "fox", pose: "search" },
  // Beside the header of Today, as still pictures (by day, and from 20:00).
  greetingDay: { character: "fox", pose: "hello" },
  greetingEvening: { character: "fox", pose: "yawn" },
} satisfies Record<string, Shown>;
