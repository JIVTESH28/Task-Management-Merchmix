import { useState } from "react";
import { useTaskHistory } from "@/api/history";
import { useStatusBook } from "@/api/statuses";
import { formatDay, localDay } from "@/components/tasks/dates";
import { Button, ErrorState, Skeleton } from "@/components/ui";
import styles from "./history.module.css";
import { describeEvent } from "./sentence";

const SHOWN_AT_FIRST = 8;

/** Writes a timestamp as a short date and time in the reader's time zone. */
function when(timestamp: string): string {
  const date = new Date(timestamp);
  return `${formatDay(localDay(date))}, ${date.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" })}`;
}

/** The history part of the task panel: who changed what and when, newest first. */
export function TaskHistory({ taskId }: { taskId: string }) {
  const [all, setAll] = useState(false);
  const { data, error, refetch } = useTaskHistory(taskId);
  const { nameOf } = useStatusBook();
  return (
    <section className={styles.section} aria-label="History">
      <h3>History</h3>
      {error && !data && <ErrorState error={error} onRetry={() => void refetch()} />}
      {!error && !data && <Skeleton variant="list" label="Loading history" />}
      {data?.length === 0 && <p className={styles.mute}>No changes yet.</p>}
      {data && data.length > 0 && (
        <ol>
          {data.slice(0, all ? undefined : SHOWN_AT_FIRST).map((event) => (
            <li key={event.id}>{describeEvent(event, nameOf)}<time dateTime={event.created_at}>{when(event.created_at)}</time></li>
          ))}
        </ol>
      )}
      {data && data.length > SHOWN_AT_FIRST && !all && <Button onClick={() => setAll(true)}>Show all {data.length} changes</Button>}
    </section>
  );
}
