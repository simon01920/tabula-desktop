// What runs while the launch screen is shown. No imports, so that the tests can run it.

export type Step = {
  run: () => Promise<unknown>;
  /** Needs the network. The student may go on without it. */
  isRemote?: boolean;
};
type Screen = {
  slow: (isRemote: boolean) => void;
  /** Whether the app must stay closed for it. */
  failed: (isRemote: boolean, error: unknown) => boolean;
};

const begin = async (run: () => Promise<unknown>) => run();

/** Waited for, however long it takes. All start at once. A failure passes, unless the screen says that it must not. */
export function essential(steps: Step[], screen: Screen) {
  const open = new Set(steps);
  let finish = () => {};
  const ready = new Promise<void>((done) => (finish = done));
  const look = () => (open.size ? screen.slow([...open].every((step) => step.isRemote)) : finish());
  const close = (step: Step) => open.delete(step) && look();
  for (const step of steps) begin(step.run).then(() => close(step), (error) => open.has(step) && !screen.failed(!!step.isRemote, error) && close(step));
  look();
  return {
    ready,
    /** The student goes on without what is missing. */
    goOn() {
      for (const step of open) close(step);
    },
  };
}

/** Never waited for: one after the other, the most wanted first. One that fails is left to its view. */
export async function ahead(steps: Step["run"][]) {
  for (const step of steps) await begin(step).catch(() => {});
}

/** For the network, once the app is in use: at once, with a signal that ends each of them after `limit` ms. */
export function warmUp(steps: ((signal: AbortSignal) => Promise<unknown>)[], limit = 5_000) {
  for (const step of steps) begin(() => step(AbortSignal.timeout(limit))).catch(() => {});
}
