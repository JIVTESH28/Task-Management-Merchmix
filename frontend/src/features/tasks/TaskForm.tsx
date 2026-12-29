import { useState, type FormEvent } from "react";
import { useUpdateTask, type TaskChanges } from "@/api/tasks";
import type { Task } from "@/api/types";
import { dateOrderError } from "@/components/tasks/dates";
import { Button, Dropdown, Field, FormError, Input, PRIORITY_OPTIONS, Textarea, useSubmit, useToast } from "@/components/ui";
import styles from "./TaskPanel.module.css";

/** Edits a task's text, priority and dates. Only fields that were changed are sent. */
export function TaskForm({ task }: { task: Task }) {
  const [draft, setDraft] = useState<TaskChanges>({});
  const { mutateAsync } = useUpdateTask(task.id);
  const toast = useToast();
  const value = { ...task, ...draft };
  const dateError = dateOrderError(value.start_date, value.due_date);
  const dirty = Object.keys(draft).length > 0;
  const valid = value.title.trim() !== "" && !dateError;

  const { submit, busy, error } = useSubmit(async () => {
    await mutateAsync({ ...draft, ...(draft.title !== undefined && { title: draft.title.trim() }) });
    setDraft({});
    toast({ title: "Task saved" });
  });

  /** Records a change, or forgets it when the field is back to its saved value. */
  const change = (changes: TaskChanges) => setDraft((old) => {
    const all = Object.entries({ ...old, ...changes });
    return Object.fromEntries(all.filter(([name, next]) => next !== task[name as keyof Task]));
  });

  /** Sends the form when it is valid. */
  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    if (dirty && valid) void submit();
  };

  return (
    <form className={styles.form} onSubmit={onSubmit}>
      <Field label="Title">
        <Input value={value.title} required maxLength={200} disabled={busy} onChange={(event) => change({ title: event.target.value })} />
      </Field>
      <Field label="Description">
        <Textarea rows={4} value={value.description} disabled={busy} placeholder="Optional" onChange={(event) => change({ description: event.target.value })} />
      </Field>
      <Field label="Priority">
        <Dropdown label="Priority" value={value.priority} disabled={busy} options={PRIORITY_OPTIONS} onChange={(priority) => change({ priority })} />
      </Field>
      <div className={styles.pair}>
        <Field label="Start date">
          <Input type="date" value={value.start_date ?? ""} disabled={busy} onChange={(event) => change({ start_date: event.target.value || null })} />
        </Field>
        <Field label="Due date" error={dateError}>
          <Input type="date" value={value.due_date ?? ""} disabled={busy} onChange={(event) => change({ due_date: event.target.value || null })} />
        </Field>
      </div>
      <FormError>{error instanceof Error && error.message}</FormError>
      {(dirty || busy) && (
        <div className={styles.actions}>
          <Button disabled={busy} onClick={() => setDraft({})}>Undo changes</Button>
          <Button type="submit" variant="primary" loading={busy} disabled={!valid}>Save</Button>
        </div>
      )}
    </form>
  );
}
