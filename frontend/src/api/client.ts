import { ApiError, send } from "./http";
import type { Session } from "./types";

export { ApiError };

interface Listener {
  onRefreshed: (session: Session) => void;
  onEnded: () => void;
}

let current: Session | null = null;
let listener: Listener | null = null;
let refreshing: Promise<Session> | null = null;

/** Sets the session whose access token goes with every request. It lives in memory only. Null signs out. */
export const setSession = (session: Session | null) => { current = session; };

/** Registers what happens when a session is renewed or ends. Returns a function that unregisters it. */
export function listenToSession(next: Listener) {
  listener = next;
  return () => { if (listener === next) listener = null; };
}

/** Runs work that uses the refresh cookie while no other tab does the same. */
export const withCookieLock = <T>(work: () => Promise<T>): Promise<T> =>
  // Browsers offer locks only on HTTPS and localhost.
  navigator.locks ? navigator.locks.request("taskboard-refresh", work) : work();

/** Gets a new session from the refresh cookie. Calls made at the same time share one request. */
export function refreshSession(): Promise<Session> {
  const before = current;
  refreshing ??= withCookieLock(() => send<Session>({ method: "POST", path: "/auth/refresh", withCookie: true }))
    .then((session) => {
      // Someone signed in or out while the request was on its way, so its answer no longer counts.
      if (current !== before) throw new ApiError(401, "unauthorized", "Your session ended.");
      current = session;
      listener?.onRefreshed(session);
      return session;
    })
    .finally(() => { refreshing = null; });
  return refreshing;
}

/** Renews the session after a 401. Ends it only when the server refuses, not when it cannot be reached. */
async function renewed(used: Session): Promise<Session> {
  if (current && current !== used) return current;
  try {
    return await refreshSession();
  } catch (error) {
    if (error instanceof ApiError && error.status === 401 && current === used) {
      current = null;
      listener?.onEnded();
    }
    throw error;
  }
}

/**
 * Sends a signed-in JSON request and returns the parsed body, or undefined for 204.
 * After a 401 it renews the session and repeats the request once, for the same person only.
 */
export async function request<T>(method: string, path: string, body?: unknown, signal?: AbortSignal): Promise<T> {
  const used = current;
  const call = { method, path, body, signal };
  try {
    return await send<T>({ ...call, token: used?.access_token });
  } catch (error) {
    if (!used || !(error instanceof ApiError) || error.status !== 401) throw error;
    const session = await renewed(used);
    if (session.user.id !== used.user.id) throw error;
    return send<T>({ ...call, token: session.access_token });
  }
}
