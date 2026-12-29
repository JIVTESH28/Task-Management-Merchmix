import { withCookieLock } from "./client";
import { send } from "./http";
import type { LoginChallenge, Session } from "./types";

/** Checks the email and password. A correct pair sends a code by email and returns its challenge. */
export const login = (email: string, password: string) =>
  send<LoginChallenge>({ method: "POST", path: "/auth/login", body: { email, password } });

/** Trades a challenge and its 6-digit code for a session. The server also sets the refresh cookie. */
export const verifyCode = (challengeId: string, code: string) => withCookieLock(() =>
  send<Session>({ method: "POST", path: "/auth/verify-2fa", body: { login_challenge_id: challengeId, code }, withCookie: true }));

/** Ends the session on the server. */
export const logout = () => withCookieLock(() => send<void>({ method: "POST", path: "/auth/logout", withCookie: true }));

/** Reads the latest code from the server's development mailbox. */
export const latestDevCode = (email: string) =>
  send<{ code: string }>({ method: "GET", path: `/dev/email-logs/latest?email=${encodeURIComponent(email)}` }).then(({ code }) => code);
