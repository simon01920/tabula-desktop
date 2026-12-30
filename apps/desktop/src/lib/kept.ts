// The last answer of every question the views ask, so that a view opens with it instead of empty and asks again meanwhile.
const MOST = 200;
const kept = new Map<string, unknown>();
const pending = new Map<string, Promise<unknown>>();
let version = 0;
let recalling = 0;

/**
 * Nothing older counts after the version has changed. It must change with every write, successful or not (planner.svelte.ts),
 * with the day and when the window comes back from the tray (Frame.svelte). Whoever changes records in another way, a sync
 * for example, has to raise it too.
 */
export function forget(now: number) {
  if (now === version) return;
  version = now;
  kept.clear();
  pending.clear();
}

/** Asks, unless the same question is on its way. Within {@link recall} the kept answer is taken instead. */
export function read<T>(key: string, ask: () => Promise<T>): Promise<T> {
  if (recalling && kept.has(key)) return Promise.resolve(kept.get(key) as T);
  const running = pending.get(key);
  if (running) return running as Promise<T>;
  const answer = ask();
  pending.set(key, answer);
  const done = (keep: () => void) => {
    if (pending.get(key) !== answer) return; // overtaken by an edit
    pending.delete(key);
    kept.delete(key);
    keep();
    if (kept.size > MOST) kept.delete(kept.keys().next().value!);
  };
  answer.then((value) => done(() => kept.set(key, value)), () => done(() => {}));
  return answer;
}

/** Asks for real, also while something else is being recalled. */
export function fresh<T>(ask: () => Promise<T>): Promise<T> {
  const before = recalling;
  recalling = 0;
  try {
    return ask();
  } finally {
    recalling = before;
  }
}

/** Shows the kept answer before the next paint: also one put together from several questions, as long as all are kept. */
export async function recall<T>(ask: () => Promise<T>, show: (value: T) => void) {
  await Promise.resolve();
  recalling++;
  (async () => ask())().then(show, () => {});
  // Kept answers need no more than these turns; the first real one comes after them, when this is over.
  for (let turn = 0; turn < 50; turn++) await Promise.resolve();
  recalling--;
}
