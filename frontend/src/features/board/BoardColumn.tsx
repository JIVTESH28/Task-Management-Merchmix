import { useDroppable } from "@dnd-kit/core";
import { SortableContext, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { memo, useMemo } from "react";
import type { Status, Task } from "@/api/types";
import { STATUS_LABELS } from "@/components/ui";
import styles from "./Board.module.css";
import { columnId } from "./dragSetup";
import { TaskCard } from "./TaskCard";

interface Props {
  status: Status;
  tasks: Task[];
  search: string;
  onStatus: (taskId: string, status: Status) => void;
}

/** One status column. An empty column is still a drop target. */
export const BoardColumn = memo(function BoardColumn({ status, tasks, search, onStatus }: Props) {
  const { setNodeRef } = useDroppable({ id: columnId(status), data: { status } });
  const ids = useMemo(() => tasks.map(({ id }) => id), [tasks]);
  return (
    <section ref={setNodeRef} className={styles.column} aria-label={STATUS_LABELS[status]}>
      <header>
        <h2>{STATUS_LABELS[status]}</h2>
        <span>{tasks.length}</span>
      </header>
      <SortableContext items={ids} strategy={verticalListSortingStrategy}>
        <ul>
          {tasks.map((task) => <TaskCard key={task.id} task={task} search={search} onStatus={onStatus} />)}
        </ul>
      </SortableContext>
      {tasks.length === 0 && <p className={styles.none}>No tasks here</p>}
    </section>
  );
});
