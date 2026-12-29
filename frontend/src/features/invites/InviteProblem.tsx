import { Link } from "react-router";
import styles from "./invites.module.css";

export type InviteProblemKind = "missing" | "dead" | "mayHaveAccount";

const PROBLEMS: Record<InviteProblemKind, { title: string; text: string }> = {
  missing: {
    title: "Open your invite link again",
    text: "This page needs the full link you were sent. Reloading the page clears it.",
  },
  dead: {
    title: "This invite link does not work",
    text: "It may be wrong, already used, cancelled or expired. Ask your admin for a new link.",
  },
  mayHaveAccount: {
    title: "Your account may already exist",
    text: "This link is no longer open, and you may have joined already. Try to sign in with the password you chose. If that fails, ask your admin for help.",
  },
};

/** Explains why an invite cannot be used and offers the sign-in page. */
export function InviteProblem({ kind }: { kind: InviteProblemKind }) {
  return (
    <div className={styles.card} role="alert">
      <h1>{PROBLEMS[kind].title}</h1>
      <p className={styles.muted}>{PROBLEMS[kind].text}</p>
      <Link className={styles.link} to="/login">Go to sign in</Link>
    </div>
  );
}
