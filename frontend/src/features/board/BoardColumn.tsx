import { useDroppable } from "@dnd-kit/core";
import { SortableContext, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { memo, useMemo } from "react";
import type { Status, StatusInfo, Task } from "@/api/types";
import { Icon, type Option } from "@/components/ui";
import styles from "./Board.module.css";
import { columnId } from "./dragSetup";
import { TaskCard } from "./TaskCard";

interface Props {
  status: StatusInfo;
  tasks: Task[];
  search: string;
  statusOptions: Option<Status>[];
  onStatus: (taskId: string, status: Status) => void;
  /** Opens the settings of the status. Left out for people who may not change it. */
  onEdit?: (status: StatusInfo) => void;
}

/** One status column. An empty column is still a drop target. */
export const BoardColumn = memo(function BoardColumn({ status, tasks, search, statusOptions, onStatus, onEdit }: Props) {
  const { key, name } = status;
  const { setNodeRef } = useDroppable({ id: columnId(key), data: { status: key } });
  const ids = useMemo(() => tasks.map(({ id }) => id), [tasks]);
  return (
    <section ref={setNodeRef} className={styles.column} aria-label={name}>
      <header>
        <h2>{name}</h2>
        <span>{tasks.length}</span>
        {onEdit && (
          <button type="button" className={styles.edit} aria-label={`Edit status ${name}`} onClick={() => onEdit(status)}>
            <Icon name="edit" size={14} />
          </button>
        )}
      </header>
      <SortableContext items={ids} strategy={verticalListSortingStrategy}>
        <ul>
          {tasks.map((task) => <TaskCard key={task.id} task={task} search={search} statusOptions={statusOptions} onStatus={onStatus} />)}
        </ul>
      </SortableContext>
      {tasks.length === 0 && <p className={styles.none}>No tasks here</p>}
    </section>
  );
});
