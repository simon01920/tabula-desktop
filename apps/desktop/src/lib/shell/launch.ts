import { preloadCode } from "$app/navigation";
import { asset } from "$app/paths";
import type { CommandError } from "../bindings/CommandError";
import type { ErrorCode } from "../bindings/ErrorCode";
import { absences, absenceSettingsForm, exams, lessonForm, library, reminderStatus, reopenStore, taskForm, tasks, timetableForm, timetableWeek, today } from "../commands";
import { errorKey } from "../i18n/core";
import { langOf, t } from "../i18n/index.svelte";
import { filesOf, states } from "../ui/characters";
import { gradedExams, missedLessons } from "../views/asks";
import { lessonIdOf } from "../views/logic";
import { motionNow } from "./motion.svelte";
import { ahead, essential, warmUp, type Step } from "./preload";

/** static/launch.js: the words under the mark, and a way out when it takes too long. */
type Failure = { code: ErrorCode; reason: string; lang?: string; retry: () => void };
declare global {
  interface Window {
    launchScreen?: { slow(isRemote: boolean, goOn: () => void): void; failed(isRemote: boolean, goOn: () => void, failure?: Failure): void; stop(): void };
  }
}

/** The characters of the empty states, decoded and kept, so that each is there in the same frame as its text. */
const drawn = [...new Set(Object.values(states).flatMap(({ character, pose }) => filesOf(`${character}-${pose}` as Parameters<typeof filesOf>[0])))].map((file) => {
  const image = new Image();
  image.src = asset(`characters/${file}.webp` as Parameters<typeof asset>[0]);
  return image;
});

/** What the first view shows, and its font. Theme, language and icons need no loading. */
const first: Step[] = [
  { run: today },
  { run: () => timetableWeek() },
  { run: library },
  { run: () => document.fonts.load('1em "Inter Tabula"').catch(() => {}) },
  { run: () => Promise.all(drawn.map((image) => image.decode().catch(() => {}))) },
];

/** What the other views ask when they open; kept.ts holds the answers. */
const next: Step["run"][] = [
  () => Promise.all((["/timetable", "/tasks", "/exams", "/absences", "/subject/[id]"] as const).map((route) => preloadCode(route))),
  async () => {
    const { week } = await timetableWeek();
    const form = week && (await timetableForm(week.timetable.id));
    const ids = new Set(week?.days.flatMap((day) => day.lessons).map((lesson) => lessonIdOf(lesson.id)));
    if (week?.rotation && form?.rotation.kind === "weekCycle") await Promise.all([...ids].map((id) => id && lessonForm(id)));
  },
  async () => {
    const { groups } = await tasks();
    const task = groups.flatMap((group) => group.tasks)[0];
    if (task) await taskForm(task.id);
  },
  () => Promise.all([exams("term"), tasks(undefined, "study"), gradedExams()]),
  () => Promise.all([absences(), absenceSettingsForm(), missedLessons()]),
  reminderStatus,
];

const whenIdle = (run: () => void) => (window.requestIdleCallback ?? setTimeout)(run);
/** Once more, after the kept answers were emptied. */
export const loadAhead = () => whenIdle(() => void ahead(next));

/**
 * The place where sync and account put what they warm up from the network (changes, entitlements, update status). It runs
 * after the app can be used and nothing ever waits for it; each one must end at its signal and may fail when offline.
 */
export const remoteWarmUps: ((signal: AbortSignal) => Promise<unknown>)[] = [];

/** The start of a new process. Resolves when the app takes over, to whether its parts may come in moving. */
export async function start(): Promise<boolean> {
  const words = window.launchScreen;
  const run: ReturnType<typeof essential> = essential(first, {
    slow: (isRemote) => words?.slow(isRemote, () => run.goOn()),
    // Only data that cannot be opened keeps the app closed: nothing in it could work. Anything else its view tells.
    failed: (isRemote, error) => {
      const code = (error as CommandError | undefined)?.code;
      if (isRemote) words?.failed(true, () => run.goOn());
      else if (code?.startsWith("storage")) words?.failed(false, () => run.goOn(), { code, reason: t(errorKey(code)), lang: langOf(errorKey(code)), retry: () => reopenStore().catch(() => {}).then(() => location.reload()) });
      else return false;
      return true;
    },
  });
  await run.ready;
  words?.stop();
  void ahead(next);
  const moves = await leaveLaunch();
  whenIdle(() => warmUp(remoteWarmUps));
  return moves;
}

/** The cross-fade from the mark to the app, as on the phone; launch.css has the same. */
const FADE = 200;

/**
 * The data is here: takes the launch screen away, but not before its one swipe has played, so that it never flashes.
 * The window appears with the launch screen, so the swipe is always still to come or under way. With less motion there is
 * none to wait for, and the change is a cut. static/launch.js sets the mark on the root element. Resolves to whether the
 * parts of the app may come in moving.
 */
async function leaveLaunch(): Promise<boolean> {
  const screen = document.getElementById("launch");
  if (!screen) return false;
  const moves = motionNow() !== "none";
  if (moves && !document.documentElement.classList.contains("launch-swiped")) {
    await new Promise((done) => {
      document.addEventListener("animationend", done, { once: true });
      // A window that never shows plays nothing: not longer than src-tauri/src/lib.rs waits, and the swipe.
      setTimeout(done, 4_000);
    });
  }
  screen.classList.add("leaving");
  performance.mark("usable"); // for measuring the start
  setTimeout(() => screen.remove(), moves ? FADE : 0);
  return moves;
}
