import { useQueryClient } from "@tanstack/react-query";
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { logout } from "@/api/auth";
import { ApiError, listenToSession, refreshSession, setSession } from "@/api/client";
import type { Session, User } from "@/api/types";
import { LoadingState } from "@/components/ui";
import styles from "./session.module.css";

const CHANNEL = "taskboard-session";

/**
 * Why nobody is signed in. `signed_out_here` means the server did not confirm it.
 * `unknown` means the server could not be asked, so the person may still have a session.
 */
type Exit = "none" | "signed_out" | "signed_out_here" | "expired" | "unknown";

interface SessionContextValue {
  user: User | null;
  exit: Exit;
  signIn: (session: Session) => void;
  signOut: () => Promise<void>;
}

const SessionContext = createContext<SessionContextValue | null>(null);

/** Returns the signed-in user with signIn and signOut. Needs a SessionProvider above it. */
export function useSession() {
  const context = useContext(SessionContext);
  if (!context) throw new Error("useSession needs a SessionProvider");
  return context;
}

/** Opens the channel that tells other tabs about signing out. Closes it on unmount. */
function useSignOutChannel(onSignedOut: () => void) {
  const channel = useRef<BroadcastChannel | null>(null);
  useEffect(() => {
    const opened = new BroadcastChannel(CHANNEL);
    opened.onmessage = onSignedOut;
    channel.current = opened;
    return () => opened.close();
  }, [onSignedOut]);
  return useCallback(() => channel.current?.postMessage("signed_out"), []);
}

/** True when the server answered and gave no session, as opposed to being down or busy. */
const isRefusal = (error: unknown) =>
  error instanceof ApiError && error.status >= 400 && error.status < 500 && error.status !== 429;

/** Keeps the signed-in user, renews the session on page load, and drops cached data when the user changes. */
export function SessionProvider({ children }: { children: ReactNode }) {
  const queryClient = useQueryClient();
  const [user, setUser] = useState<User | null>(null);
  const [exit, setExit] = useState<Exit>("none");
  const [checking, setChecking] = useState(true);
  const userId = useRef<string | null>(null);

  /** Shows a session. Cached data of a different person is dropped first. */
  const show = useCallback((session: Session) => {
    if (userId.current !== session.user.id) queryClient.clear();
    userId.current = session.user.id;
    setUser(session.user);
    setExit("none");
  }, [queryClient]);

  /** Forgets the session and everything loaded with it. */
  const leave = useCallback((reason: Exit) => {
    setSession(null);
    void queryClient.cancelQueries();
    queryClient.clear();
    userId.current = null;
    setUser(null);
    setExit(reason);
  }, [queryClient]);

  const signIn = useCallback((session: Session) => {
    setSession(session);
    show(session);
  }, [show]);

  const tellOtherTabs = useSignOutChannel(useCallback(() => leave("signed_out"), [leave]));

  const signOut = useCallback(async () => {
    const reason = await logout().then(() => "signed_out" as const, () => "signed_out_here" as const);
    leave(reason);
    tellOtherTabs();
  }, [leave, tellOtherTabs]);

  useEffect(() => listenToSession({ onRefreshed: show, onEnded: () => leave("expired") }), [show, leave]);

  useEffect(() => {
    refreshSession()
      .catch((error) => { if (!isRefusal(error)) setExit("unknown"); })
      .finally(() => setChecking(false));
  }, []);

  const value = useMemo(() => ({ user, exit, signIn, signOut }), [user, exit, signIn, signOut]);
  if (checking) return <div className={styles.start}><LoadingState label="Opening Taskboard" rows={3} /></div>;
  return <SessionContext value={value}>{children}</SessionContext>;
}
