import { useStopTimer } from "@/api/time";
import { formatMinutes } from "@/components/planning/duration";
import { Button, useErrorToast, useSubmit, useToast } from "@/components/ui";

/** Stops the running timer and says how much time was saved. */
export function StopButton() {
  const { mutateAsync } = useStopTimer();
  const toast = useToast();
  const reportError = useErrorToast();
  const { submit, busy } = useSubmit(() => mutateAsync(undefined, {
    onSuccess: ({ minutes, task_title }) => toast({ title: `${formatMinutes(minutes ?? 0)} saved`, text: task_title }),
    onError: (error) => reportError("Timer not stopped", error),
  }));
  return <Button variant="primary" loading={busy} aria-label="Stop timer" onClick={() => void submit()}>Stop</Button>;
}
