import { useStartTimer, useTimer } from "@/api/time";
import { Button, FormError, useSubmit, useToast } from "@/components/ui";
import { Clock } from "./Clock";
import { StopButton } from "./StopButton";
import styles from "./time.module.css";

/** Starts the timer on a task, or shows its clock with a Stop button while it runs. */
export function TimerControl({ taskId }: { taskId: string }) {
  const entry = useTimer().data?.entry ?? null;
  const { mutateAsync } = useStartTimer(taskId);
  const toast = useToast();
  const { submit, busy, error } = useSubmit(() => mutateAsync(undefined, {
    onSuccess: () => { if (entry) toast({ title: "Your other timer was stopped and saved", text: entry.task_title }); },
  }));
  if (entry?.started_at && entry.task_id === taskId) {
    return <div className={styles.running}><Clock startedAt={entry.started_at} /><StopButton /></div>;
  }
  return (
    <div>
      <Button variant="primary" loading={busy} onClick={() => void submit()}>Start timer</Button>
      {entry && <p className={styles.mute}>This stops and saves your timer on “{entry.task_title}”.</p>}
      <FormError>{error instanceof Error && error.message}</FormError>
    </div>
  );
}
