import { useState } from "react";
import { useUndatedTasks } from "@/api/calendar";
import { TaskLink } from "@/components/planning/TaskLink";
import { Button, Card, ErrorState, PriorityTag, Skeleton } from "@/components/ui";
import styles from "./roadmap.module.css";

interface UndatedTasksProps { boardIds: string[]; person: string | null }

/** Open tasks without a date, which have no place on the timeline. They load when the list is opened. */
export function UndatedTasks(props: UndatedTasksProps) {
  const [open, setOpen] = useState(false);
  return (
    <section className={styles.undated} aria-label="Tasks without dates">
      <header>
        <h2>Tasks without dates</h2>
        <Button aria-expanded={open} disabled={props.boardIds.length === 0} onClick={() => setOpen(!open)}>{open ? "Hide" : "Show"}</Button>
      </header>
      {open && <UndatedList {...props} />}
    </section>
  );
}

/** Loads and lists the tasks without dates. */
function UndatedList({ boardIds, person }: UndatedTasksProps) {
  const { tasks, isPending, error, retry } = useUndatedTasks(boardIds, person);
  if (error) return <ErrorState error={error} onRetry={retry} />;
  if (isPending) return <Skeleton variant="list" label="Loading tasks without dates" />;
  if (tasks.length === 0) return <p>Every open task has a date.</p>;
  return (
    <Card>
      <ul>
        {tasks.map((task) => (
          <li key={task.id}><TaskLink taskId={task.id}>{task.title}</TaskLink><PriorityTag priority={task.priority} /></li>
        ))}
      </ul>
    </Card>
  );
}
