import { useState, type FormEvent } from "react";
import { useAcceptInvite, type InvitePreview } from "@/api/invites";
import { Button, Field, FormError, Input, useSubmit } from "@/components/ui";
import styles from "./invites.module.css";
import { checkPasswords, PASSWORD_MAX, PASSWORD_MIN, type PasswordErrors } from "./password";

interface PasswordFormProps {
  token: string; person: InvitePreview; onAccepted: () => void; onFailed: (error: Error) => void;
}

/** Asks for a new password twice and creates the account. Reports success, or why it failed. */
export function PasswordForm({ token, person, onAccepted, onFailed }: PasswordFormProps) {
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [errors, setErrors] = useState<PasswordErrors>({});
  const accept = useAcceptInvite();
  const { submit, busy } = useSubmit(() =>
    accept.mutateAsync({ token, password }, { onSuccess: onAccepted, onError: onFailed }));

  /** Checks both passwords, then accepts the invite. */
  const save = (event: FormEvent) => {
    event.preventDefault();
    const found = checkPasswords(password, confirm);
    setErrors(found);
    if (!found.password && !found.confirm) void submit();
  };

  return (
    <form className={styles.form} onSubmit={save} noValidate>
      <Field label="Email"><Input type="email" value={person.email} readOnly autoComplete="username" /></Field>
      <Field label={`Password (${PASSWORD_MIN} to ${PASSWORD_MAX} characters)`} error={errors.password}>
        <Input type="password" value={password} onChange={(event) => setPassword(event.target.value)} autoComplete="new-password" />
      </Field>
      <Field label="Confirm password" error={errors.confirm}>
        <Input type="password" value={confirm} onChange={(event) => setConfirm(event.target.value)} autoComplete="new-password" />
      </Field>
      <FormError>{accept.error?.message}</FormError>
      <Button type="submit" variant="primary" loading={busy}>{accept.error ? "Try again" : "Create account"}</Button>
    </form>
  );
}
