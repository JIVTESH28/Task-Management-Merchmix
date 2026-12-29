import { useState } from "react";
import { useDeleteTask } from "@/api/tasks";
import type { Task } from "@/api/types";
import { useSession } from "@/app/session";
import { Button, Dialog, FormError, useSubmit, useToast } from "@/components/ui";
import styles from "./TaskPanel.module.css";

/** A delete button that asks first. Shown to admins only. Calls onDeleted once the task is gone. */
export function DeleteTask({ task, onDeleted }: { task: Task; onDeleted: () => void }) {
  const [asking, setAsking] = useState(false);
  const { user } = useSession();
  const { mutateAsync } = useDeleteTask(task.id);
  const toast = useToast();
  const { submit, busy, error } = useSubmit(async () => {
    await mutateAsync();
    toast({ title: "Task deleted", text: task.title });
    onDeleted();
  });
  const extra = task.subtask_count > 0 ? `, together with its ${task.subtask_count} ${task.subtask_count === 1 ? "subtask" : "subtasks"}` : "";
  if (user?.role !== "admin") return null;

  return (
    <>
      <Button variant="ghost" onClick={() => setAsking(true)}>Delete</Button>
      <Dialog open={asking} onClose={() => setAsking(false)} title="Delete this task?">
        <div className={styles.form}>
          <p>“{task.title}” will be gone for good{extra}.</p>
          <FormError>{error instanceof Error && error.message}</FormError>
          <div className={styles.actions}>
            <Button onClick={() => setAsking(false)}>Keep it</Button>
            <Button variant="danger" loading={busy} onClick={() => void submit()}>Delete task</Button>
          </div>
        </div>
      </Dialog>
    </>
  );
}
