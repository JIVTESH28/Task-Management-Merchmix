import { useStatusBook } from "@/api/statuses";
import type { Task } from "@/api/types";
import { dueMark, formatDay } from "./dates";
import styles from "./tasks.module.css";

const WORDS = { overdue: "Overdue", soon: "Due soon" };

/** Shows a task's due date with an overdue or due-soon mark. Renders nothing without a due date. */
export function DueDate({ task }: { task: Pick<Task, "due_date" | "status"> }) {
  const { isDone } = useStatusBook();
  if (!task.due_date) return null;
  const mark = isDone(task.status) === false ? dueMark(task.due_date) : null;
  return (
    <span className={styles.due} data-mark={mark ?? undefined}>
      {mark && <strong>{WORDS[mark]}</strong>}
      <time dateTime={task.due_date}>{formatDay(task.due_date)}</time>
    </span>
  );
}
