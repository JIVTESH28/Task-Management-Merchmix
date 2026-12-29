import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { memo, type KeyboardEventHandler } from "react";
import { Link } from "react-router";
import type { Status, Task } from "@/api/types";
import { Dropdown, Icon, type Option } from "@/components/ui";
import styles from "./Board.module.css";
import { CardContent } from "./CardContent";

interface Props {
  task: Task;
  /** The filters in the address, kept when a task is opened. */
  search: string;
  statusOptions: Option<Status>[];
  onStatus: (taskId: string, status: Status) => void;
}

/** Keeps a press inside a control from starting a drag. */
const stop = (event: { stopPropagation: () => void }) => event.stopPropagation();

/** A card that can be dragged with the mouse or a long press, or with the keyboard through its handle. */
export const TaskCard = memo(function TaskCard({ task, search, statusOptions, onStatus }: Props) {
  const { attributes, listeners, setNodeRef, setActivatorNodeRef, transform, transition, isDragging } = useSortable({
    id: task.id, data: { status: task.status },
  });
  const { onKeyDown, ...pressListeners } = listeners ?? {};
  return (
    <li
      ref={setNodeRef} className={styles.card} data-dragging={isDragging || undefined} data-testid="card"
      style={{ transform: CSS.Translate.toString(transform), transition }} {...pressListeners}
    >
      <CardContent
        task={task}
        title={<Link to={{ pathname: `task/${task.id}`, search }} draggable={false}>{task.title}</Link>}
        handle={(
          <button
            {...attributes} onKeyDown={onKeyDown as KeyboardEventHandler | undefined} ref={setActivatorNodeRef} type="button"
            className={styles.handle} aria-label={`Move ${task.title}`}
          >
            <Icon name="grip" />
          </button>
        )}
        status={(
          <div className={styles.status} onMouseDown={stop} onTouchStart={stop}>
            <Dropdown label={`Status of ${task.title}`} value={task.status} options={statusOptions} onChange={(status) => onStatus(task.id, status)} />
          </div>
        )}
      />
    </li>
  );
});
