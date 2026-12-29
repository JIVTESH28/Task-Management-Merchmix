import { useState, type FormEvent } from "react";
import { verifyCode } from "@/api/auth";
import { ApiError } from "@/api/client";
import type { LoginChallenge, Session } from "@/api/types";
import { Button, Field, FormError, Input, useSubmit } from "@/components/ui";
import { DevCode } from "./DevCode";
import styles from "./LoginPage.module.css";
import { loginMessage } from "./loginMessage";
import { useCountdown } from "./useCountdown";

const CODE_LENGTH = 6;

interface Props {
  email: string;
  challenge: LoginChallenge;
  onSignedIn: (session: Session) => void;
  onBack: () => void;
}

/** Formats seconds as minutes and seconds, such as 4:05. */
const clock = (seconds: number) => `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, "0")}`;

/** The second sign-in step: takes the 6-digit code from the email and reports the session. */
export function CodeStep({ email, challenge, onSignedIn, onBack }: Props) {
  const [code, setCode] = useState("");
  const left = useCountdown(challenge.expires_in_seconds);
  const { submit, busy, error } = useSubmit(async () => onSignedIn(await verifyCode(challenge.login_challenge_id, code)));
  const expired = left === 0;

  /** Sends the code when it is complete. */
  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    if (code.length === CODE_LENGTH && !expired) void submit();
  };

  return (
    <form className={styles.form} onSubmit={onSubmit}>
      <div>
        <h1>Enter your code</h1>
        <p className={styles.mute}>We sent a 6-digit code to {email}.</p>
      </div>
      <FormError>{expired ? "This code has expired. Go back to get a new one." : error !== null && loginMessage(error)}</FormError>
      <Field label="Code">
        <Input
          className={styles.code} inputMode="numeric" autoComplete="one-time-code" autoFocus required placeholder="000000"
          aria-invalid={error instanceof ApiError && error.code === "invalid_code" ? true : undefined}
          value={code} onChange={(event) => setCode(event.target.value.replace(/\D/g, "").slice(0, CODE_LENGTH))}
        />
      </Field>
      {!expired && <p className={styles.mute}>The code works for {clock(left)} more.</p>}
      <Button type="submit" variant="primary" loading={busy} disabled={code.length < CODE_LENGTH || expired}>{busy ? "Signing in" : "Sign in"}</Button>
      <Button onClick={onBack}>Back to sign in</Button>
      {import.meta.env.DEV && <DevCode email={email} onCode={setCode} />}
    </form>
  );
}
