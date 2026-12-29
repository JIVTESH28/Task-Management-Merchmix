import { useState, type FormEvent } from "react";
import { useStatusBook } from "@/api/statuses";
import { useCreateTask } from "@/api/tasks";
import type { Task, TaskRef } from "@/api/types";
import { DueDate } from "@/components/tasks/DueDate";
import { Button, FormError, Input, StatusTag, useSubmit } from "@/components/ui";
import styles from "./TaskPanel.module.css";
import { TaskRefLink } from "./TaskRefLink";

/** The subtasks with a progress bar, and a line to add one. */
export function Subtasks({ task, subtasks, canAdd }: { task: Task; subtasks: TaskRef[]; canAdd: boolean }) {
  const { isDone } = useStatusBook();
  const done = subtasks.filter(({ status }) => isDone(status)).length;
  return (
    <section className={styles.section} aria-label="Subtasks">
      <header>
        <h3>Subtasks</h3>
        {subtasks.length > 0 && <span>{done} of {subtasks.length} done</span>}
      </header>
      {subtasks.length > 0 && <progress value={done} max={subtasks.length} aria-label="Subtasks done" />}
      <ul>
        {subtasks.map((subtask) => (
          <li key={subtask.id}><TaskRefLink task={subtask} /><DueDate task={subtask} /><StatusTag status={subtask.status} /></li>
        ))}
      </ul>
      {subtasks.length === 0 && !canAdd && <p className={styles.mute}>None.</p>}
      {canAdd && <AddSubtask parent={task} />}
    </section>
  );
}

/** Adds a subtask by title. It goes on the parent's board. */
function AddSubtask({ parent }: { parent: Task }) {
  const [title, setTitle] = useState("");
  const { mutateAsync } = useCreateTask();
  const { submit, busy, error } = useSubmit(async () => {
    await mutateAsync({ title: title.trim(), parent_id: parent.id, board_id: parent.board_id });
    setTitle("");
  });

  /** Sends the title when there is one. */
  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    if (title.trim()) void submit();
  };

  return (
    <form className={styles.add} onSubmit={onSubmit}>
      <Input aria-label="New subtask" placeholder="Add a subtask" maxLength={200} value={title} onChange={(event) => setTitle(event.target.value)} />
      <Button type="submit" loading={busy} disabled={!title.trim()}>Add</Button>
      <FormError>{error instanceof Error && error.message}</FormError>
    </form>
  );
}
