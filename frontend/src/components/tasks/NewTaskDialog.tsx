import { useState, type FormEvent } from "react";
import { GENERAL_BOARD_ID, useBoards } from "@/api/boards";
import { useCreateTask } from "@/api/tasks";
import type { Priority } from "@/api/types";
import { Button, Dialog, Dropdown, Field, FormError, Input, PRIORITY_OPTIONS, Textarea, useSubmit, useToast } from "@/components/ui";
import { dateOrderError } from "./dates";
import styles from "./tasks.module.css";

interface Props {
  boardId?: string;
  onClose: () => void;
}

const EMPTY = { title: "", description: "", start_date: "", due_date: "" };

/** The form for a new task. It starts on `boardId`, or on the General board. */
export function NewTaskDialog({ boardId = GENERAL_BOARD_ID, onClose }: Props) {
  const [text, setText] = useState(EMPTY);
  const [priority, setPriority] = useState<Priority>("medium");
  const [board, setBoard] = useState(boardId);
  const { data: boards = [] } = useBoards();
  const { mutateAsync } = useCreateTask();
  const toast = useToast();
  const title = text.title.trim();
  const dateError = dateOrderError(text.start_date, text.due_date);

  const { submit, busy, error } = useSubmit(async () => {
    await mutateAsync({
      title, priority, board_id: board, description: text.description.trim(),
      start_date: text.start_date || null, due_date: text.due_date || null,
    });
    toast({ title: "Task created", text: title });
    onClose();
  });

  /** Returns the props that bind one text field to the form state. */
  const bind = (name: keyof typeof EMPTY) => ({
    value: text[name],
    onChange: (event: { target: { value: string } }) => setText((old) => ({ ...old, [name]: event.target.value })),
  });

  /** Sends the form when it is complete. */
  const onSubmit = (event: FormEvent) => {
    event.preventDefault();
    if (title && !dateError) void submit();
  };

  return (
    <Dialog open onClose={onClose} title="New task">
      <form className={styles.form} onSubmit={onSubmit}>
        <Field label="Title"><Input {...bind("title")} required maxLength={200} placeholder="What needs doing?" autoFocus /></Field>
        <Field label="Description"><Textarea {...bind("description")} placeholder="Optional" /></Field>
        <div className={styles.pair}>
          <Field label="Priority"><Dropdown label="Priority" value={priority} options={PRIORITY_OPTIONS} onChange={setPriority} /></Field>
          {boards.length > 0 && (
            <Field label="Board">
              <Dropdown label="Board" value={board} options={boards.map(({ id, name }) => ({ value: id, label: name }))} onChange={setBoard} />
            </Field>
          )}
        </div>
        <div className={styles.pair}>
          <Field label="Start date"><Input type="date" {...bind("start_date")} /></Field>
          <Field label="Due date" error={dateError}><Input type="date" {...bind("due_date")} /></Field>
        </div>
        <FormError>{error instanceof Error && error.message}</FormError>
        <div className={styles.actions}>
          <Button onClick={onClose}>Cancel</Button>
          <Button type="submit" variant="primary" loading={busy} disabled={!title || !!dateError}>Create task</Button>
        </div>
      </form>
    </Dialog>
  );
}
