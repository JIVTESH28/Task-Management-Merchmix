import type { ReactNode } from "react";
import { ApiError } from "@/api/client";
import { Button } from "./Button";
import { Card } from "./Card";
import styles from "./States.module.css";

/** Grey moving lines shown while data loads. */
export function LoadingState({ label = "Loading", rows = 5 }: { label?: string; rows?: number }) {
  return (
    <Card role="status" aria-label={label}>
      {Array.from({ length: rows }, (_, row) => <div key={row} className={styles.line} />)}
    </Card>
  );
}

/** Says that there is nothing to show and, when given, offers an action. */
export function EmptyState({ title, text, action }: { title: string; text: string; action?: ReactNode }) {
  return (
    <Card className={styles.state}>
      <h2>{title}</h2>
      <p>{text}</p>
      {action}
    </Card>
  );
}

const TITLES: Record<number, string> = {
  0: "We could not reach the server",
  403: "You do not have access",
  404: "Not found",
};

/** Shows a failed request in plain words with a retry button. */
export function ErrorState({ error, onRetry }: { error: unknown; onRetry?: () => void }) {
  const known = error instanceof ApiError ? error : null;
  return (
    <Card className={styles.state} role="alert">
      <h2>{(known && TITLES[known.status]) ?? "Something went wrong"}</h2>
      <p>{known?.message ?? "Please try again."}</p>
      {onRetry && <Button variant="primary" onClick={onRetry}>Try again</Button>}
    </Card>
  );
}
