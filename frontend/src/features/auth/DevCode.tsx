import { latestDevCode } from "@/api/auth";
import { Button, FormError, useSubmit } from "@/components/ui";
import styles from "./LoginPage.module.css";

/** Fills in the code from the server's development mailbox. For development builds only. */
export function DevCode({ email, onCode }: { email: string; onCode: (code: string) => void }) {
  const { submit, busy, error } = useSubmit(async () => onCode(await latestDevCode(email)));
  return (
    <div className={styles.accounts}>
      <p className={styles.mute}>Local development only</p>
      <Button loading={busy} onClick={() => void submit()}>Show development code</Button>
      <FormError>{error instanceof Error && error.message}</FormError>
    </div>
  );
}
