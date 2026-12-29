import type { Task } from "@/api/types";
import { DueDate } from "@/components/tasks/DueDate";
import { formatDay } from "@/components/tasks/dates";
import { PriorityTag } from "@/components/ui";
import styles from "./TaskPanel.module.css";

/** The read-only description, priority, dates and assignee of a task. */
export function TaskFacts({ task }: { task: Task }) {
  return (
    <>
      <p className={styles.description}>{task.description || "No description."}</p>
      <dl className={styles.facts}>
        <dt>Priority</dt><dd><PriorityTag priority={task.priority} /></dd>
        <dt>Start date</dt><dd>{task.start_date ? formatDay(task.start_date) : "Not set"}</dd>
        <dt>Due date</dt><dd>{task.due_date ? <DueDate task={task} /> : "Not set"}</dd>
        <dt>Assigned to</dt><dd>{task.assigned_to_name ?? "Nobody"}</dd>
      </dl>
    </>
  );
}
