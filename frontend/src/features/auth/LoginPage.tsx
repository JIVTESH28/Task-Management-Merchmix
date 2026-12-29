import { useState } from "react";
import { Navigate, useLocation } from "react-router";
import type { LoginChallenge } from "@/api/types";
import { useSession } from "@/app/session";
import { CodeStep } from "./CodeStep";
import { Intro } from "./Intro";
import styles from "./LoginPage.module.css";
import { PasswordStep } from "./PasswordStep";

const NOTICES = {
  none: null,
  signed_out: "You are signed out.",
  signed_out_here: "You are signed out here, but the server did not confirm it. The session may still be active there.",
  expired: "Your session ended. Sign in again to carry on.",
  unknown: "We could not reach the server to check if you are still signed in. Reload to try again, or sign in.",
};

/** The two-step sign-in page. Signed-in visitors go on to the page they asked for, or to the start page. */
export function LoginPage() {
  const { user, exit, signIn } = useSession();
  const { state } = useLocation();
  const [email, setEmail] = useState("");
  const [challenge, setChallenge] = useState<LoginChallenge | null>(null);
  if (user) return <Navigate to={state?.from ?? "/"} replace />;

  return (
    <div className={styles.page}>
      <title>Sign in · Taskboard</title>
      <Intro />
      <main className={styles.side}>
        {challenge
          ? <CodeStep email={email} challenge={challenge} onSignedIn={signIn} onBack={() => setChallenge(null)} />
          : <PasswordStep email={email} onEmail={setEmail} notice={NOTICES[exit]} onChallenge={setChallenge} />}
      </main>
    </div>
  );
}
