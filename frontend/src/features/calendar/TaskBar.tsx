import type { CSSProperties, ReactNode } from "react";
import type { Task } from "@/api/types";
import { isOverdue } from "@/components/planning/days";
import { TaskLink } from "@/components/planning/TaskLink";
import { Icon, PRIORITY_LABELS } from "@/components/ui";
import styles from "./calendar.module.css";

interface TaskBarProps { task: Task; today: string; cutLeft?: boolean; cutRight?: boolean; style?: CSSProperties; onClick?: () => void; children?: ReactNode }

/** A task as a bar: darker for a higher priority, struck through when finished, marked when overdue. */
export function TaskBar({ task, today, cutLeft, cutRight, style, onClick, children }: TaskBarProps) {
  const overdue = isOverdue(task, today);
  const state = task.completed_at ? "finished" : overdue ? "overdue" : "open";
  return (
    <TaskLink
      taskId={task.id} className={styles.bar} style={style} onClick={onClick} title={task.title}
      data-priority={task.priority} data-state={state} data-cut-left={cutLeft || undefined} data-cut-right={cutRight || undefined}
      aria-label={`${task.title}, ${PRIORITY_LABELS[task.priority]} priority, ${state}`}
    >
      {state === "finished" && <Icon name="check" size={13} />}
      {overdue && <b aria-hidden="true">!</b>}
      <span>{task.title}</span>
      {children}
    </TaskLink>
  );
}
