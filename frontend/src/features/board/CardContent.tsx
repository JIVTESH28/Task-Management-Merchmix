import type { ReactNode } from "react";
import type { Task } from "@/api/types";
import { DueDate } from "@/components/tasks/DueDate";
import { Avatar, Icon, PriorityTag } from "@/components/ui";
import styles from "./Board.module.css";

/** The content every card shows: title, priority, due date, assignee and subtask progress. */
export function CardContent({ task, title, handle, status }: { task: Task; title: ReactNode; handle: ReactNode; status?: ReactNode }) {
  const { subtask_count: count, subtasks_done: done } = task;
  return (
    <>
      <div className={styles.head}>
        <h3>{title}</h3>
        {handle}
      </div>
      <div className={styles.facts}>
        <PriorityTag priority={task.priority} />
        <DueDate task={task} />
        {count > 0 && (
          <span className={styles.subtasks} role="img" aria-label={`${done} of ${count} subtasks done`}>
            <Icon name="check" size={14} />{done}/{count}
          </span>
        )}
      </div>
      <div className={styles.foot}>
        <div className={styles.status}>{status}</div>
        {task.assigned_to_name
          ? <Avatar name={task.assigned_to_name} />
          : <span className={styles.nobody} role="img" aria-label="Unassigned" title="Unassigned" />}
      </div>
    </>
  );
}

/** The copy of a card that follows the pointer during a drag. */
export function HeldCard({ task }: { task: Task }) {
  return (
    <div className={`${styles.card} ${styles.held}`}>
      <CardContent task={task} title={task.title} handle={<span className={styles.handle}><Icon name="grip" /></span>} />
    </div>
  );
}
