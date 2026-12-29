import { vi } from "vitest";

type Listening = Pick<EventTarget, "addEventListener" | "removeEventListener">;

/** Treats `true` and `{ capture: true }` as the same, as the browser does. */
const capture = (options?: boolean | AddEventListenerOptions) => (typeof options === "object" ? !!options.capture : !!options);

/**
 * Counts listeners on window and document, running intervals and timers.
 * Returns a function that lists what is still active, and one that restores the originals.
 */
export function trackLeaks() {
  const active = new Set<string>();
  const ids = new WeakMap<object, number>();
  let nextId = 0;
  /** Gives each listener a stable number, so that adding and removing match. */
  const idOf = (value: object) => {
    if (!ids.has(value)) ids.set(value, nextId++);
    return ids.get(value);
  };

  const spies = ([["window", window], ["document", document]] as [string, Listening][]).flatMap(([name, target]) => {
    const add = target.addEventListener.bind(target);
    const remove = target.removeEventListener.bind(target);
    return [
      vi.spyOn(target, "addEventListener").mockImplementation((type, listener, options) => {
        if (listener) active.add(`${name} ${type} ${idOf(listener)} ${capture(options)}`);
        add(type, listener, options);
      }),
      vi.spyOn(target, "removeEventListener").mockImplementation((type, listener, options) => {
        if (listener) active.delete(`${name} ${type} ${idOf(listener)} ${capture(options)}`);
        remove(type, listener, options);
      }),
    ];
  });

  const real = { setInterval, clearInterval, setTimeout, clearTimeout };
  vi.stubGlobal("setInterval", (run: () => void, ms?: number) => {
    const id = real.setInterval(run, ms);
    active.add(`interval ${id}`);
    return id;
  });
  vi.stubGlobal("clearInterval", (id: number) => {
    active.delete(`interval ${id}`);
    real.clearInterval(id);
  });
  vi.stubGlobal("setTimeout", (run: () => void, ms?: number) => {
    const id = real.setTimeout(() => {
      active.delete(`timeout ${id}`);
      run();
    }, ms);
    active.add(`timeout ${id}`);
    return id;
  });
  vi.stubGlobal("clearTimeout", (id: number) => {
    active.delete(`timeout ${id}`);
    real.clearTimeout(id);
  });

  return {
    active: () => [...active].sort(),
    restore: () => {
      spies.forEach((spy) => spy.mockRestore());
      vi.unstubAllGlobals();
    },
  };
}
