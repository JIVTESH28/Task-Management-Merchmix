import { useState } from "react";
import { useDeleteTime } from "@/api/time";
import type { TimeEntry } from "@/api/types";
import { formatMinutes } from "@/components/planning/duration";
import { formatDay } from "@/components/tasks/dates";
import { Button, Dialog, FormError, Icon, useSubmit } from "@/components/ui";
import styles from "./time.module.css";

/** Lists saved time, newest first. Each entry can be deleted after a check. */
export function TimeEntries({ entries }: { entries: TimeEntry[] }) {
  const [leaving, setLeaving] = useState<TimeEntry | null>(null);
  return (
    <>
      <ul className={styles.entries}>
        {entries.map((entry) => (
          <li key={entry.id}>
            <div>
              <strong>{entry.minutes === null ? "Running now" : formatMinutes(entry.minutes)}</strong>
              <small>{entry.user_name}, {formatDay(entry.work_date)}{entry.source === "timer" && ", timer"}</small>
              {entry.note && <p>{entry.note}</p>}
            </div>
            {entry.minutes !== null && (
              <button type="button" aria-label={`Delete ${formatMinutes(entry.minutes)} by ${entry.user_name} on ${formatDay(entry.work_date)}`} onClick={() => setLeaving(entry)}>
                <Icon name="close" size={15} />
              </button>
            )}
          </li>
        ))}
      </ul>
      {leaving && <DeleteEntry entry={leaving} onClose={() => setLeaving(null)} />}
    </>
  );
}

/** Asks before a time entry is deleted, then deletes it. */
function DeleteEntry({ entry, onClose }: { entry: TimeEntry; onClose: () => void }) {
  const { mutateAsync } = useDeleteTime();
  const { submit, busy, error } = useSubmit(() => mutateAsync(entry.id, { onSuccess: onClose }));
  return (
    <Dialog open onClose={onClose} title="Delete this time?">
      <p>{formatMinutes(entry.minutes ?? 0)} by {entry.user_name} on {formatDay(entry.work_date)} will be removed for good.</p>
      <FormError>{error instanceof Error && error.message}</FormError>
      <div className={styles.actions}>
        <Button onClick={onClose}>Keep it</Button>
        <Button variant="danger" loading={busy} onClick={() => void submit()}>Delete time</Button>
      </div>
    </Dialog>
  );
}
