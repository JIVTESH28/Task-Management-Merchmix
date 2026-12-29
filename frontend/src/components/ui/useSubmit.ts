import { useCallback, useRef, useState } from "react";

/**
 * Wraps an async action so that it cannot run twice at once.
 * Returns the guarded function, whether it is running, and the last error or null.
 */
export function useSubmit<A extends unknown[]>(action: (...args: A) => Promise<unknown>) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const running = useRef(false);

  const submit = useCallback(async (...args: A) => {
    // A second click can arrive before the disabled button is drawn, so state alone is not enough.
    if (running.current) return;
    running.current = true;
    setBusy(true);
    setError(null);
    try {
      await action(...args);
    } catch (failure) {
      setError(failure);
    } finally {
      running.current = false;
      setBusy(false);
    }
  }, [action]);

  return { submit, busy, error };
}
