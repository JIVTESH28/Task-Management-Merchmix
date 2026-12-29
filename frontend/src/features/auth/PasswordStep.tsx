import { useState, type FormEvent } from "react";
import { login } from "@/api/auth";
import { ApiError } from "@/api/client";
import type { LoginChallenge } from "@/api/types";
import { Button, Field, FormError, Input, useSubmit } from "@/components/ui";
import styles from "./LoginPage.module.css";
import { loginMessage } from "./loginMessage";
import { TestAccounts } from "./TestAccounts";

interface Props {
  email: string;
  onEmail: (email: string) => void;
  /** A line above the form, such as why the visitor is here. */
  notice: string | null;
  onChallenge: (challenge: LoginChallenge) => void;
}

/** The email and password form. Reports the challenge for the code step. */
export function PasswordStep({ email, onEmail, notice, onChallenge }: Props) {
  const [password, setPassword] = useState("");
  const [visible, setVisible] = useState(false);
  const { submit, busy, error } = useSubmit(async () => onChallenge(await login(email.trim(), password)));
  const wrong = error instanceof ApiError && error.code === "invalid_credentials" ? true : undefined;

  /** Sends the form without reloading the page. */
  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    void submit();
  };

  return (
    <form className={styles.form} onSubmit={onSubmit}>
      <div>
        <h1>Sign in</h1>
        <p className={styles.mute}>Use your work email and password.</p>
      </div>
      {notice && !error && <p role="status" className={styles.notice}>{notice}</p>}
      <FormError>{error !== null && loginMessage(error)}</FormError>
      <Field label="Email">
        <Input
          type="email" required autoComplete="username" placeholder="you@company.com" aria-invalid={wrong}
          value={email} onChange={(event) => onEmail(event.target.value)}
        />
      </Field>
      <Field label="Password">
        <div className={styles.password}>
          <Input
            type={visible ? "text" : "password"} required maxLength={128} autoComplete="current-password"
            placeholder="Your password" aria-invalid={wrong}
            value={password} onChange={(event) => setPassword(event.target.value)}
          />
          <button type="button" aria-label={visible ? "Hide password" : "Show password"} onClick={() => setVisible(!visible)}>
            {visible ? "Hide" : "Show"}
          </button>
        </div>
      </Field>
      <Button type="submit" variant="primary" loading={busy}>{busy ? "Checking" : "Continue"}</Button>
      <p className={styles.mute}>Next, we send a 6-digit code to your email. Forgot your password? Ask your admin to reset it.</p>
      {import.meta.env.DEV && (
        <TestAccounts onPick={(account) => {
          onEmail(account.email);
          setPassword(account.password);
        }} />
      )}
    </form>
  );
}
