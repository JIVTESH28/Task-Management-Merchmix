import { useState } from "react";
import { useTaskTime } from "@/api/time";
import { formatMinutes } from "@/components/planning/duration";
import { Button, ErrorState, Skeleton } from "@/components/ui";
import { AddTime } from "./AddTime";
import styles from "./time.module.css";
import { TimeEntries } from "./TimeEntries";
import { TimerControl } from "./TimerControl";

/** The time part of the task panel: timer, adding time by hand, saved time and the total. */
export function TimeTracker({ taskId }: { taskId: string }) {
  const [adding, setAdding] = useState(false);
  const { data, error, refetch } = useTaskTime(taskId);
  return (
    <section className={styles.section} aria-label="Time">
      <header><h3>Time</h3>{data && <strong>{formatMinutes(data.total_minutes)} in total</strong>}</header>
      {error && !data && <ErrorState error={error} onRetry={() => void refetch()} />}
      {!error && !data && <Skeleton variant="list" label="Loading time" />}
      {data && (
        <>
          <div className={styles.controls}>
            <TimerControl taskId={taskId} />
            {!adding && <Button onClick={() => setAdding(true)}>Add time</Button>}
          </div>
          {adding && <AddTime taskId={taskId} onDone={() => setAdding(false)} />}
          {data.entries.length > 0 ? <TimeEntries entries={data.entries} /> : <p className={styles.mute}>No time logged yet.</p>}
        </>
      )}
    </section>
  );
}
