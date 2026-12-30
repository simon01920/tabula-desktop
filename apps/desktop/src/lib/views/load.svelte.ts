import type { CommandError } from "../bindings/CommandError";
import { planner } from "./planner.svelte";

/**
 * Asks a command again when state it reads changes, after every edit, every few seconds (a lesson boundary, midnight)
 * and when the window comes back (sleep and wake). Call during component setup.
 */
export function load<T>(ask: () => Promise<T>, every = 10_000) {
  let data = $state.raw<T>();
  let error = $state.raw<CommandError>();
  let again = () => {};
  $effect(() => {
    void planner.version;
    let live = true;
    let asked = 0;
    const run = () => {
      const mine = ++asked;
      ask().then(
        (value) => {
          if (live && mine === asked) [data, error] = [value, undefined];
        },
        (reason) => {
          if (live && mine === asked) error = reason;
        },
      );
    };
    again = run;
    run(); // synchronous, so the state `ask` reads becomes a dependency of this effect
    const timer = setInterval(run, every);
    addEventListener("focus", run);
    document.addEventListener("visibilitychange", run);
    return () => {
      live = false;
      clearInterval(timer);
      removeEventListener("focus", run);
      document.removeEventListener("visibilitychange", run);
    };
  });
  return {
    /** Asks at once, besides the regular times. */
    refresh: () => again(),
    get data() {
      return data;
    },
    get error() {
      return error;
    },
  };
}
